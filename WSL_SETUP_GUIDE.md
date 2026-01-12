# Complete WSL Setup Guide for Linera Development

## 🎯 Overview

This guide will help you set up Linera development environment in WSL (Windows Subsystem for Linux) and understand everything from installation to running your first app.

---

## Part 1: WSL Setup & Installation

### Step 1: Install WSL (if not already installed)

**Check if WSL is installed:**
```bash
wsl --list --verbose
```

**If WSL is not installed:**

1. Open PowerShell as Administrator
2. Run:
   ```powershell
   wsl --install -d Ubuntu
   ```
3. Restart your computer
4. Set up Ubuntu with a username and password

**If WSL is installed but you need Ubuntu:**
```powershell
wsl --install -d Ubuntu
```

### Step 2: Access WSL

**From Windows:**
- Open Ubuntu from Start Menu, OR
- Open PowerShell and type `wsl`

**From Windows Terminal:**
- Open Windows Terminal
- Click the dropdown arrow and select "Ubuntu"

**Working Directory:**
- WSL has access to your Windows files at `/mnt/c/`
- Example: `C:\Users\parth\Desktop\gmic-buildathon` becomes `/mnt/c/Users/parth/Desktop/gmic-buildathon`

---

## Part 2: Installing Dependencies in WSL

### Step 1: Update System

```bash
sudo apt update
sudo apt upgrade -y
```

### Step 2: Install Rust

```bash
# Download and run Rust installer
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Choose option 1 (default installation)
# Press Enter

# Reload shell environment
source ~/.cargo/env

# IMPORTANT: Update to latest stable Rust (required for Linera SDK 0.15.7)
# The SDK requires Cargo that supports lock file version 4
rustup update stable
rustup default stable

# Verify installation (should show 1.80+)
rustc --version
cargo --version
```

**Note:** If you have an older Rust version (like 1.75.0), you MUST update it. The Linera SDK packages use lock file version 4, which requires Cargo 1.78.0 or newer.

### Step 3: Install Node.js

```bash
# Install Node.js using NodeSource repository
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt install -y nodejs

# Verify installation
node --version
npm --version
```

### Step 4: Install Build Dependencies

```bash
# Install essential build tools
sudo apt install -y build-essential pkg-config libssl-dev

# Install Protocol Buffer Compiler (protoc)
sudo apt install -y protobuf-compiler

# Install LLVM/Clang (needed for some Rust crates)
sudo apt install -y llvm clang libclang-dev

# Verify installations
protoc --version
clang --version
```

### Step 5: Install WASM Target

```bash
rustup target add wasm32-unknown-unknown
```

### Step 6: Install Linera SDK

**Important:** Make sure you have Rust 1.78.0 or newer (see Step 2). Older versions will fail with "lock file version 4" error.

```bash
# Install Linera service and storage service
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7

# This will take 5-10 minutes. Wait for completion.

# Verify installation
linera --version
```

**If you get "lock file version 4" error:**
```bash
# Update Rust to latest stable
rustup update stable
rustup default stable

# Verify version (should be 1.78.0+)
cargo --version

# Retry installation
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
```

---

## Part 3: Working with Your Project from WSL

### Accessing Your Project

```bash
# Navigate to your project
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# Or create a symlink for easier access
ln -s /mnt/c/Users/parth/Desktop/gmic-buildathon ~/gmic-buildathon
cd ~/gmic-buildathon
```

### Important Notes:

1. **Performance**: Working directly in `/mnt/c/` is slower. For better performance:
   - Copy project to WSL home: `cp -r /mnt/c/Users/parth/Desktop/gmic-buildathon ~/gmic-buildathon`
   - Work in `~/gmic-buildathon`
   - Copy back when done (if needed)

2. **File Permissions**: WSL may show permission issues with Windows files. If needed:
   ```bash
   sudo chmod -R 755 /mnt/c/Users/parth/Desktop/gmic-buildathon
   ```

3. **Line Endings**: Windows uses CRLF, Linux uses LF. Git usually handles this, but if you see issues:
   ```bash
   git config --global core.autocrlf input
   ```

---

## Part 4: Complete Project Setup Guide

### Understanding the Linera Workflow

```
1. Write Code (Rust + React)
   ↓
2. Build Contract (compile to WASM)
   ↓
3. Setup Wallet (get test chain)
   ↓
4. Publish Module (upload contract to network)
   ↓
5. Create Application (instantiate your app)
   ↓
6. Start Services (run backend + frontend)
   ↓
7. Access App (open in browser)
```

---

### Phase 1: Project Structure

A Linera app has this structure:

```
your-project/
├── Cargo.toml              # Rust project config
├── src/
│   ├── lib.rs              # Type definitions
│   ├── contract.rs         # Smart contract logic
│   ├── service.rs          # GraphQL API
│   └── state.rs            # State management
├── web-frontend/
│   ├── package.json        # Node.js dependencies
│   ├── src/                # React frontend
│   └── public/             # Static files
└── README.md
```

---

### Phase 2: Writing Your Smart Contract

#### 2.1 Define Types (`src/lib.rs`)

```rust
use linera_sdk::base::{AccountOwner, Timestamp};
use serde::{Deserialize, Serialize};

// Define what your message looks like
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Message {
    pub sender: AccountOwner,
    pub content: String,
    pub timestamp: Timestamp,
}

// Define what operations users can perform
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum Operation {
    SendMessage { content: String },
    UpdateProfile { name: String },
}

// Define the ABI (Application Binary Interface)
pub struct MyAppAbi;

impl linera_sdk::contract::ContractAbi for MyAppAbi {
    type Operation = Operation;
    type Response = ();
}

impl linera_sdk::service::ServiceAbi for MyAppAbi {
    type Query = async_graphql::Request;
    type QueryResponse = async_graphql::Response;
}
```

#### 2.2 Write Contract Logic (`src/contract.rs`)

```rust
use linera_sdk::{
    base::{WithServiceAbi, ContractAbi},
    contract::Contract,
    views::ViewStorageContext,
};
use my_app::{MyAppAbi, Operation};

linera_sdk::contract!(MyAppContract);

pub struct MyAppContract {
    state: MyAppState,
}

#[async_trait]
impl Contract for MyAppContract {
    type Message = (); // No cross-chain messages
    type Parameters = ();
    type InstantiationArgument = ();

    async fn load(_context: &ViewStorageContext) -> Self {
        MyAppContract {
            state: MyAppState::load(_context).await,
        }
    }

    async fn execute_operation(
        &mut self,
        operation: Operation,
    ) -> Result<(), linera_sdk::base::ApplicationCallResult> {
        match operation {
            Operation::SendMessage { content } => {
                // 1. Validate
                if content.is_empty() {
                    return Err(linera_sdk::base::ApplicationCallResult::default());
                }
                
                // 2. Save to state
                let message = Message {
                    sender: self.context().authenticated_signer().unwrap(),
                    content,
                    timestamp: self.context().system_time(),
                };
                
                self.state.messages.insert(&message_id, message).await?;
                
                // 3. Success
                Ok(())
            }
            Operation::UpdateProfile { name } => {
                // Update user profile
                Ok(())
            }
        }
    }

    async fn execute_message(&mut self, _message: ()) -> Result<(), linera_sdk::base::ApplicationCallResult> {
        Ok(())
    }

    async fn store(self) {
        self.state.save().await;
    }
}

impl WithContractAbi for MyAppContract {
    type Abi = MyAppAbi;
}
```

#### 2.3 Define State (`src/state.rs`)

```rust
use linera_views::{views::MapView, views::ViewStorageContext};

pub struct MyAppState {
    pub messages: MapView<String, Message>,
    pub user_count: RegisterView<u64>,
}

impl MyAppState {
    pub async fn load(context: &ViewStorageContext) -> Self {
        MyAppState {
            messages: MapView::load(context).await,
            user_count: RegisterView::load(context).await,
        }
    }

    pub async fn save(&self) {
        self.messages.save().await;
        self.user_count.save().await;
    }
}
```

#### 2.4 Write GraphQL Service (`src/service.rs`)

```rust
use linera_sdk::{
    base::{WithServiceAbi},
    views::ViewStorageContext,
    service::Service,
};
use async_graphql::{Object, Schema, EmptySubscription};
use my_app::MyAppAbi;

linera_sdk::service!(MyAppService);

pub struct MyAppService {
    state: MyAppState,
}

#[async_trait]
impl Service for MyAppService {
    type Query = QueryRoot;
    type Parameters = ();

    async fn query_application(
        self: Arc<Self>,
        request: async_graphql::Request,
    ) -> async_graphql::Response {
        let schema = Schema::build(QueryRoot, MutationRoot, EmptySubscription)
            .data(self)
            .finish();
        schema.execute(request).await
    }
}

impl WithServiceAbi for MyAppService {
    type Abi = MyAppAbi;
}

#[Object]
impl QueryRoot {
    async fn messages(&self) -> Vec<Message> {
        // Return all messages from state
        self.state.messages.iter().collect()
    }
}
```

---

### Phase 3: Building Your Contract

```bash
# Navigate to project directory
cd ~/your-project

# Build for WebAssembly
cargo build --release --target wasm32-unknown-unknown

# This creates:
# - target/wasm32-unknown-unknown/release/your_app_contract.wasm
# - target/wasm32-unknown-unknown/release/your_app_service.wasm
```

---

### Phase 4: Wallet Setup & Chain Configuration

#### 4.1 Set Environment Variables

```bash
# Set Linera environment variables (add to ~/.bashrc for persistence)
export LINERA_WALLET="$HOME/.local/share/linera/wallet.json"
export LINERA_KEYSTORE="$HOME/.local/share/linera/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.local/share/linera/wallet.db"

# Reload shell
source ~/.bashrc
```

#### 4.2 Initialize Wallet

```bash
# Initialize wallet with testnet faucet
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# This will:
# - Create wallet files
# - Generate a key pair
# - Print your wallet information
```

**Output Example:**
```
Wallet created successfully!

Chain ID: e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650
Owner ID: a1b2c3d4e5f6...

Save these values! You'll need them.
```

#### 4.3 Request Test Chain (Get Free Test Tokens)

```bash
# Request a chain from the faucet
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net

# This gives you test tokens to use
```

#### 4.4 View Wallet Information

```bash
# Show wallet details
linera wallet show

# This shows:
# - Chain IDs you own
# - Your owner ID
# - Account balances
```

**Save These Values:**
- **Chain ID**: Your blockchain address (like `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`)
- **Owner ID**: Your wallet address (like `a1b2c3d4e5f6...`)
- **Application ID**: Will be created in next step

---

### Phase 5: Publishing Your Contract

#### 5.1 Publish Module

```bash
# Publish both contract and service WASM files
linera publish-module \
    target/wasm32-unknown-unknown/release/your_app_contract.wasm \
    target/wasm32-unknown-unknown/release/your_app_service.wasm

# Output:
# Module published successfully!
# Module ID: f1a2b3c4d5e6f7...
```

**Save the Module ID!** You'll need it to create your app.

#### 5.2 Create Application

```bash
# Create an instance of your app on your chain
linera create-application \
    <MODULE_ID> \
    <CHAIN_ID> \
    --json-argument '{}'

# Replace:
# - <MODULE_ID> with the ID from step 5.1
# - <CHAIN_ID> with your Chain ID from wallet

# Output:
# Application created successfully!
# Application ID: x1y2z3a4b5c6...
```

**Save the Application ID!** You'll need it to access your app.

---

### Phase 6: Running Your Application

#### 6.1 Start Linera Service (Terminal 1)

```bash
# Start the Linera service (runs your smart contract)
linera service --port 8080

# Keep this terminal open!
# The service must keep running
```

**What this does:**
- Runs your smart contract
- Provides GraphQL API at `http://localhost:8080`
- Handles blockchain operations
- Manages state

#### 6.2 Start Frontend (Terminal 2)

Open a **new terminal** (keep service running):

```bash
# Navigate to frontend directory
cd ~/your-project/web-frontend

# Install dependencies (first time only)
npm install

# Start development server
npm run dev

# Usually runs on http://localhost:3000
```

#### 6.3 Access Your Application

Open browser and navigate to:

```
http://localhost:3000/<CHAIN_ID>?app=<APP_ID>&owner=<OWNER_ID>&port=8080
```

**Replace:**
- `<CHAIN_ID>` - Your Chain ID from wallet
- `<APP_ID>` - Your Application ID from step 5.2
- `<OWNER_ID>` - Your Owner ID from wallet

**Example:**
```
http://localhost:3000/e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650?app=x1y2z3a4b5c6d7e8f9&owner=a1b2c3d4e5f6g7h8i9j0&port=8080
```

---

## Part 5: Verifying Your App is On-Chain

### Method 1: Check Wallet Status

```bash
# Show wallet information
linera wallet show

# Look for your Application ID in the output
# If it's listed, your app is on-chain!
```

### Method 2: Query Application State

```bash
# Query your application
linera query-application <APP_ID> <CHAIN_ID>

# This queries the current state of your app
# If it returns data, your app is on-chain and working!
```

### Method 3: Check Service Logs

```bash
# In the terminal where 'linera service' is running
# Look for logs like:
# - "Application <APP_ID> loaded"
# - "Query received for application <APP_ID>"
# - "Operation executed successfully"

# These logs confirm your app is on-chain
```

### Method 4: Test GraphQL API Directly

```bash
# Test GraphQL endpoint
curl -X POST http://localhost:8080 \
  -H "Content-Type: application/json" \
  -d '{
    "query": "{ messages { content timestamp } }"
  }'

# If you get a response (even if empty), your app is on-chain!
```

### Method 5: Check Frontend Connection

1. Open browser DevTools (F12)
2. Go to Network tab
3. Look for requests to `localhost:8080`
4. If you see successful GraphQL requests, your app is connected and on-chain!

---

## Part 6: Common Workflows

### Workflow 1: Making Changes to Your Contract

```bash
# 1. Edit your Rust code
nano src/contract.rs

# 2. Rebuild
cargo build --release --target wasm32-unknown-unknown

# 3. Publish new module
linera publish-module \
    target/wasm32-unknown-unknown/release/your_app_contract.wasm \
    target/wasm32-unknown-unknown/release/your_app_service.wasm

# 4. Create new application instance (apps are immutable!)
linera create-application <NEW_MODULE_ID> <CHAIN_ID>

# 5. Use new Application ID in frontend URL
```

### Workflow 2: Starting Fresh (New Wallet/Chain)

```bash
# Remove old wallet (careful! This deletes your wallet)
rm -rf ~/.local/share/linera/

# Initialize new wallet
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# Request new chain
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net

# Start fresh with new Chain ID and Owner ID
```

### Workflow 3: Checking Application State

```bash
# View all your applications
linera wallet show

# Query specific application
linera query-application <APP_ID> <CHAIN_ID>

# View chain state
linera query-chain <CHAIN_ID>
```

---

## Part 7: Troubleshooting

### Problem: "Module not found" when publishing

**Solution:**
```bash
# Make sure you're in the project root
pwd

# Check if WASM files exist
ls -la target/wasm32-unknown-unknown/release/*.wasm

# Rebuild if needed
cargo build --release --target wasm32-unknown-unknown
```

### Problem: "Chain not found" error

**Solution:**
```bash
# Verify your Chain ID
linera wallet show

# Make sure you're using the correct Chain ID
# It should be a long hexadecimal string
```

### Problem: Frontend can't connect to service

**Solution:**
```bash
# 1. Make sure service is running
ps aux | grep linera

# 2. Check if port 8080 is in use
netstat -tulpn | grep 8080

# 3. Try different port
linera service --port 8081

# 4. Update frontend URL with new port
```

### Problem: "Permission denied" errors

**Solution:**
```bash
# Fix file permissions
sudo chmod -R 755 ~/.local/share/linera/

# Or recreate wallet directory
mkdir -p ~/.local/share/linera
```

### Problem: Build fails with "protoc not found"

**Solution:**
```bash
# Install protobuf compiler
sudo apt install -y protobuf-compiler

# Verify installation
protoc --version
```

---

## Part 8: Quick Reference

### Essential Commands

```bash
# Wallet Management
linera wallet init --faucet https://faucet.testnet-conway.linera.net
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
linera wallet show

# Building
cargo build --release --target wasm32-unknown-unknown

# Publishing
linera publish-module target/wasm32-unknown-unknown/release/app_contract.wasm target/wasm32-unknown-unknown/release/app_service.wasm

# Creating App
linera create-application <MODULE_ID> <CHAIN_ID> --json-argument '{}'

# Running
linera service --port 8080
cd web-frontend && npm run dev

# Querying
linera query-application <APP_ID> <CHAIN_ID>
linera query-chain <CHAIN_ID>
```

### Environment Variables

Add to `~/.bashrc`:
```bash
export LINERA_WALLET="$HOME/.local/share/linera/wallet.json"
export LINERA_KEYSTORE="$HOME/.local/share/linera/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.local/share/linera/wallet.db"
```

---

## Part 9: Next Steps

1. ✅ **Follow this guide** to set up WSL and install dependencies
2. ✅ **Create a simple app** following Phase 2-5
3. ✅ **Test the workflow** with the existing Snapmessage project
4. ✅ **Build your own app** using this as a template
5. ✅ **Experiment** with different features and operations

---

## Resources

- **Linera Docs**: https://linera.io/docs
- **Rust Book**: https://doc.rust-lang.org/book/
- **React Docs**: https://react.dev/
- **GraphQL Docs**: https://graphql.org/learn/

---

**Remember**: 
- Keep your Chain ID, Owner ID, Module ID, and Application ID safe!
- The Linera service must be running for your app to work
- Apps are immutable - to update, create a new instance
- Test everything on testnet before going to mainnet

Good luck building on Linera! 🚀
