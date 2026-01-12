# Complete Beginner's Guide: Building Linera Apps for Wavehack

## 📚 Table of Contents
1. [What is Linera?](#what-is-linera)
2. [What You Need to Install](#what-you-need-to-install)
3. [Step-by-Step Installation](#step-by-step-installation)
4. [Understanding How It Works](#understanding-how-it-works)
5. [Building Your First App](#building-your-first-app)
6. [Running Your App](#running-your-app)
7. [How Everything Works Together](#how-everything-works-together)
8. [Common Questions](#common-questions)

---

## What is Linera?

**Linera** is a blockchain platform designed for real-time, interactive applications. Think of it like this:

- **Traditional Blockchains** (like Ethereum): One big chain where everyone competes for space (slow, expensive)
- **Linera**: Each user gets their own lightweight "microchain" (fast, cheap, real-time)

### Key Concepts:

1. **Microchains**: Each user has their own chain, eliminating bottlenecks
2. **Instant Finality**: Transactions complete immediately (no waiting for confirmations)
3. **Real-Time**: Apps update instantly like modern web apps
4. **GraphQL API**: Modern API that lets you query data easily
5. **WASM Smart Contracts**: Write contracts in Rust (fast and secure)

### Why This Matters:

- Build apps that feel as fast as Web2 but are fully decentralized
- No gas wars or network congestion
- Perfect for real-time games, messaging, prediction markets, etc.

---

## What You Need to Install

To build Linera apps, you need:

1. **Rust** - Programming language for smart contracts
2. **Node.js** - JavaScript runtime for frontend
3. **Cargo** - Rust's package manager (comes with Rust)
4. **WASM Target** - To compile Rust to WebAssembly
5. **Linera SDK** - Tools to interact with Linera blockchain
6. **Git** - Version control (optional but recommended)

---

## ⚠️ Important: Windows Users

**For Windows users, we STRONGLY recommend using WSL (Windows Subsystem for Linux):**

1. **Why WSL?** 
   - Better compatibility with Rust tooling
   - Easier dependency management
   - Native Linux environment
   - Avoids Windows-specific compilation issues

2. **Quick WSL Setup:**
   ```powershell
   # In PowerShell (as Administrator)
   wsl --install -d Ubuntu
   # Restart computer, then open Ubuntu
   ```

3. **See `WSL_SETUP_GUIDE.md` for complete WSL installation guide**

4. **Windows Installation (Not Recommended):**
   - Requires Visual Studio Build Tools
   - Requires LLVM/Clang installation
   - More complex setup
   - See Windows-specific steps below (but WSL is easier!)

---

## Step-by-Step Installation

### Step 1: Install Rust

Rust is the programming language used for smart contracts.

**Windows:**
1. Download Rust installer: https://rustup.rs/
2. Run the installer
3. Follow the instructions (choose "1" for default installation)
4. Restart your terminal

**Or using PowerShell:**
```powershell
# Download and run installer
Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile rustup-init.exe
.\rustup-init.exe
# Choose option 1 (default installation)
# Restart terminal after installation
```

**Verify installation:**
```powershell
rustc --version
cargo --version
```

You should see version numbers like `rustc 1.75.0` and `cargo 1.75.0`.

### Step 2: Install Node.js

Node.js is needed for the frontend (React app).

1. Download Node.js: https://nodejs.org/ (download LTS version)
2. Run the installer
3. Check "Add to PATH" if available
4. Restart your terminal

**Verify installation:**
```powershell
node --version
npm --version
```

You should see version numbers like `v18.17.0` and `9.6.7`.

### Step 3: Install WASM Target

WASM (WebAssembly) is what Rust compiles to for smart contracts.

```powershell
rustup target add wasm32-unknown-unknown
```

**Verify installation:**
```powershell
rustup target list --installed
```

You should see `wasm32-unknown-unknown` in the list.

### Step 4: Install Linera SDK

The Linera SDK provides tools to interact with the blockchain.

```powershell
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
```

This might take 5-10 minutes. Wait for it to complete.

**Verify installation:**
```powershell
linera --version
```

You should see something like `linera 0.15.7`.

### Step 5: Install Git (Optional but Recommended)

Git is used for version control and downloading code.

1. Download Git: https://git-scm.com/download/win
2. Run installer (use default options)
3. Restart terminal

**Verify installation:**
```powershell
git --version
```

---

## Understanding How It Works

### Architecture Overview

```
┌─────────────────────────────────────────────────┐
│              Your Computer                      │
│                                                 │
│  ┌──────────────┐         ┌──────────────┐    │
│  │   Frontend   │────────▶│   Backend    │    │
│  │  (React App) │         │  (Linera     │    │
│  │              │◀────────│   Service)   │    │
│  └──────────────┘         └──────────────┘    │
│         │                         │            │
│         │                         │            │
│         ▼                         ▼            │
│  ┌─────────────────────────────────────────┐  │
│  │      Smart Contract (Rust/WASM)         │  │
│  │  - Business Logic                       │  │
│  │  - State Management                     │  │
│  │  - Data Storage                         │  │
│  └─────────────────────────────────────────┘  │
│                         │                      │
│                         ▼                      │
│              ┌──────────────────┐              │
│              │  Linera Network  │              │
│              │  (Blockchain)    │              │
│              └──────────────────┘              │
└─────────────────────────────────────────────────┘
```

### Components Explained:

#### 1. **Smart Contract (Rust)**
- **What it is**: The "brain" of your app - handles all logic
- **Location**: `src/` folder
- **Files**:
  - `lib.rs` - Defines types and structures
  - `contract.rs` - Business logic (what happens when users interact)
  - `service.rs` - GraphQL API (how frontend queries data)
  - `state.rs` - Data storage (where data is stored)

#### 2. **Frontend (React)**
- **What it is**: The user interface - what users see and interact with
- **Location**: `web-frontend/` folder
- **Technology**: React, JavaScript, HTML, CSS
- **Purpose**: Display UI, handle user input, connect to backend

#### 3. **Linera Service**
- **What it is**: Connects your app to the Linera network
- **What it does**: 
  - Runs your smart contract
  - Provides GraphQL API
  - Manages blockchain interactions
  - Handles wallet connections

#### 4. **GraphQL API**
- **What it is**: How frontend talks to backend
- **Three types**:
  - **Queries**: Get data (like "get all messages")
  - **Mutations**: Change data (like "send a message")
  - **Subscriptions**: Real-time updates (like "new message arrived")

---

## Building Your First App

### Understanding the Build Process

Building a Linera app has these steps:

1. **Write Code** → Write Rust code for contract, React code for frontend
2. **Compile** → Convert Rust code to WASM (WebAssembly)
3. **Publish** → Upload your contract to Linera network
4. **Create App** → Create an instance of your app on a chain
5. **Run** → Start services and access your app

### Step-by-Step Build Process

#### Step 1: Setup Your Project Structure

A Linera app has this structure:

```
your-app/
├── Cargo.toml          # Rust project configuration
├── src/                # Smart contract source code
│   ├── lib.rs          # Type definitions
│   ├── contract.rs     # Contract logic
│   ├── service.rs      # GraphQL API
│   └── state.rs        # State management
├── web-frontend/       # React frontend
│   ├── package.json    # Node.js dependencies
│   └── src/            # Frontend source code
└── README.md           # Documentation
```

#### Step 2: Write Your Smart Contract

**lib.rs** - Define your data types:
```rust
// Define what a "Message" looks like
pub struct Message {
    pub sender: String,
    pub content: String,
    pub timestamp: u64,
}

// Define what operations users can do
pub enum Operation {
    SendMessage { content: String },
    UpdateProfile { name: String },
}
```

**contract.rs** - Write business logic:
```rust
// When user sends a message, what happens?
async fn execute_operation(&mut self, operation: Operation) {
    match operation {
        Operation::SendMessage { content } => {
            // 1. Validate the message
            // 2. Save it to state
            // 3. Emit an event (for real-time updates)
        }
    }
}
```

**state.rs** - Manage data storage:
```rust
// Where messages are stored
pub struct AppState {
    pub messages: MapView<String, Message>,
    pub user_count: RegisterView<u64>,
}
```

#### Step 3: Compile Your Contract

Compile Rust code to WASM:

```powershell
# Navigate to your project
cd your-app

# Build for WebAssembly
cargo build --release --target wasm32-unknown-unknown
```

This creates files in:
- `target/wasm32-unknown-unknown/release/your_app_contract.wasm`
- `target/wasm32-unknown-unknown/release/your_app_service.wasm`

#### Step 4: Setup Linera Wallet

Before publishing, you need a wallet:

```powershell
# Set environment variables (Windows PowerShell)
$env:LINERA_WALLET = "$HOME\.config\wallet.json"
$env:LINERA_KEYSTORE = "$HOME\.config\keystore.json"
$env:LINERA_STORAGE = "rocksdb:$HOME\.config\wallet.db"

# Initialize wallet (first time only)
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# Request a test chain (get free test coins)
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
```

This gives you:
- A wallet (to sign transactions)
- A chain ID (your personal blockchain)
- Test tokens (for testing)

#### Step 5: Publish Your Contract

Upload your compiled contract to Linera:

```powershell
# Publish both contract and service
linera publish-module target/wasm32-unknown-unknown/release/your_app_{contract,service}.wasm
```

This returns a **Module ID** (like `a1b2c3d4...`). Save this!

#### Step 6: Create Your App

Create an instance of your app on your chain:

```powershell
# Replace MODULE_ID with the ID from step 5
# Replace CHAIN_ID with your chain ID from wallet
linera create-application MODULE_ID CHAIN_ID
```

This returns an **Application ID** (like `x1y2z3...`). Save this too!

#### Step 7: Build Frontend (if you have one)

```powershell
cd web-frontend
npm install          # Install dependencies
npm run build        # Build for production (optional)
```

---

## Running Your App

### Step 1: Start Linera Service

This runs your smart contract and provides the API:

```powershell
# In one terminal
linera service --port 8080
```

Keep this terminal open! The service needs to keep running.

### Step 2: Start Frontend

In a **new terminal**:

```powershell
cd web-frontend
npm install          # First time only
npm run dev          # Start development server
```

This usually runs on `http://localhost:3000`

### Step 3: Access Your App

Open your browser and go to:
```
http://localhost:3000/[CHAIN_ID]?app=[APP_ID]&owner=[OWNER_ID]&port=8080
```

Replace:
- `[CHAIN_ID]` - Your chain ID
- `[APP_ID]` - Your application ID
- `[OWNER_ID]` - Your wallet owner ID (from `linera wallet show`)

---

## How Everything Works Together

### Complete Flow: User Sends a Message

Let's trace what happens when a user sends a message:

```
1. USER ACTION
   User types message and clicks "Send" button
   ↓
2. FRONTEND (React)
   - Validates input (message not empty, etc.)
   - Prepares GraphQL mutation
   - Sends request to GraphQL API
   ↓
3. GRAPHQL API (service.rs)
   - Receives mutation request
   - Validates signature (if needed)
   - Schedules operation
   ↓
4. LINERA SERVICE
   - Picks up scheduled operation
   - Routes to contract
   ↓
5. SMART CONTRACT (contract.rs)
   - execute_operation() is called
   - Validates message content
   - Updates state (saves message)
   - Emits event (for real-time updates)
   ↓
6. STATE (state.rs)
   - Message saved to MapView
   - Counters updated
   - Changes persisted to blockchain
   ↓
7. EVENT EMISSION
   - Event added to stream
   ↓
8. GRAPHQL SUBSCRIPTION
   - Frontend subscribed to events
   - Receives new message event
   ↓
9. FRONTEND UPDATE
   - React component re-renders
   - Message appears in UI
   - User sees their message!
```

### Real-Time Updates

Linera supports real-time updates through GraphQL subscriptions:

1. **Frontend subscribes** to event stream
2. **Contract emits events** when things happen
3. **Frontend receives updates** automatically
4. **UI updates instantly** (no refresh needed!)

---

## Common Questions

### Q: What's the difference between a contract and a service?

**Contract**: The logic that runs on the blockchain. Handles operations, validates data, updates state.

**Service**: The API layer. Provides GraphQL interface so frontend can query data and send mutations.

Think of it like:
- **Contract** = The engine of a car
- **Service** = The dashboard (how you interact with the engine)

### Q: What are Views (MapView, RegisterView)?

Views are how Linera stores data efficiently:

- **MapView**: Like a dictionary/object - key-value pairs
  - Example: `MapView<AccountOwner, UserProfile>` - user address → profile data
- **RegisterView**: Single value
  - Example: `RegisterView<u64>` - total message count

### Q: What's the difference between Operations and Messages?

- **Operations**: Actions on the current chain (executed immediately)
  - Example: User sends a message on their chain
- **Messages**: Cross-chain communications (executed on target chain)
  - Example: User sends message to someone on a different chain

### Q: How do I test my app?

1. **Local Testing**: Run `linera service` locally, test with frontend
2. **Testnet**: Use `--faucet https://faucet.testnet-conway.linera.net`
3. **Check Logs**: Look at terminal output for errors
4. **Browser Console**: Check browser DevTools for frontend errors

### Q: How do I debug?

1. **Rust Contract**: Use `log::info!()` and check service logs
2. **Frontend**: Use `console.log()` and browser DevTools
3. **GraphQL**: Use browser DevTools Network tab to see queries
4. **State**: Use `linera wallet show` to see chain state

### Q: What if something doesn't work?

1. **Check versions**: Make sure Rust, Node.js, Linera SDK are updated
2. **Check logs**: Look at terminal output
3. **Check wallet**: Make sure wallet is initialized
4. **Check network**: Make sure service is running
5. **Restart**: Sometimes restarting services helps

### Q: How do I update my contract?

1. Make changes to Rust code
2. Rebuild: `cargo build --release --target wasm32-unknown-unknown`
3. Publish new module: `linera publish-module ...`
4. Create new app instance (or update existing if supported)

---

## Quick Reference Commands

### Setup
```powershell
# Initialize wallet
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# Request chain
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net

# View wallet
linera wallet show
```

### Build
```powershell
# Build contract
cargo build --release --target wasm32-unknown-unknown

# Install frontend dependencies
cd web-frontend
npm install
```

### Deploy
```powershell
# Publish module
linera publish-module target/wasm32-unknown-unknown/release/app_{contract,service}.wasm

# Create application
linera create-application MODULE_ID CHAIN_ID
```

### Run
```powershell
# Terminal 1: Start service
linera service --port 8080

# Terminal 2: Start frontend
cd web-frontend
npm run dev
```

---

## Next Steps

1. **Install all dependencies** (follow installation steps above)
2. **Try running the Snapmessage app** (see HOW_TO_RUN.md)
3. **Study the code** (look at src/ and web-frontend/src/)
4. **Make small changes** (change colors, add features)
5. **Build your own app** (start simple, add features gradually)

## Resources

- **Linera Docs**: https://linera.io/docs
- **Rust Book**: https://doc.rust-lang.org/book/
- **React Docs**: https://react.dev/
- **GraphQL Docs**: https://graphql.org/learn/

---

**Remember**: Building blockchain apps takes time. Start simple, test often, and don't be afraid to ask questions! 🚀
