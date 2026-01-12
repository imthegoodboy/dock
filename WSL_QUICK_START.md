# WSL Quick Start Guide for Linera

## 🚀 Quick Installation (In WSL)

### 1. Open WSL (Ubuntu)

From Windows:
- Open "Ubuntu" from Start Menu, OR
- Open PowerShell: `wsl`

### 2. Install Everything

```bash
# Update system
sudo apt update && sudo apt upgrade -y

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# IMPORTANT: Update to latest stable (required for Linera SDK)
rustup update stable
rustup default stable

# Install Node.js
curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
sudo apt install -y nodejs

# Install build dependencies
sudo apt install -y build-essential pkg-config libssl-dev protobuf-compiler llvm clang libclang-dev

# Install WASM target
rustup target add wasm32-unknown-unknown

# Install Linera SDK
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7

# Verify
rustc --version
node --version
linera --version
```

### 3. Access Your Project

```bash
# Navigate to project (from Windows)
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# OR copy to WSL for better performance
cp -r /mnt/c/Users/parth/Desktop/gmic-buildathon ~/gmic-buildathon
cd ~/gmic-buildathon
```

---

## 📋 Essential Commands

### Setup Wallet (First Time)

```bash
# Set environment variables
export LINERA_WALLET="$HOME/.local/share/linera/wallet.json"
export LINERA_KEYSTORE="$HOME/.local/share/linera/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.local/share/linera/wallet.db"

# Initialize wallet
linera wallet init --faucet https://faucet.testnet-conway.linera.net

# Request test chain
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net

# View wallet info (SAVE THESE VALUES!)
linera wallet show
```

**Save These:**
- Chain ID (long hex string)
- Owner ID (hex string)

### Build & Deploy

```bash
# Build contract
cargo build --release --target wasm32-unknown-unknown

# Publish module
MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm)
echo "Module ID: $MODULE_ID"

# Create application (use your CHAIN_ID)
APP_ID=$(linera create-application $MODULE_ID $CHAIN_ID)
echo "Application ID: $APP_ID"
```

**Save:**
- Module ID
- Application ID

### Run Application

**Terminal 1:**
```bash
linera service --port 8080
```

**Terminal 2:**
```bash
cd web-frontend
npm install
npm run dev
```

**Access:**
```
http://localhost:3000/<CHAIN_ID>?app=<APP_ID>&owner=<OWNER_ID>&port=8080
```

---

## ✅ How to Verify App is On-Chain

### Method 1: Check Wallet
```bash
linera wallet show
# Look for your Application ID
```

### Method 2: Query Application
```bash
linera query-application <APP_ID> <CHAIN_ID>
# Returns app state if on-chain
```

### Method 3: Check Service Logs
```bash
# In terminal running 'linera service'
# Look for: "Application <APP_ID> loaded"
```

### Method 4: Test GraphQL
```bash
curl -X POST http://localhost:8080 \
  -H "Content-Type: application/json" \
  -d '{"query": "{ messages { content } }"}'
```

### Method 5: Frontend Connection
- Open browser DevTools (F12)
- Check Network tab for requests to `localhost:8080`
- Success = on-chain!

---

## 📚 Full Documentation

See `WSL_SETUP_GUIDE.md` for complete guide with:
- Detailed installation steps
- Complete project setup
- Troubleshooting
- All workflows

---

**Remember:** 
- Save Chain ID, Owner ID, Module ID, Application ID
- Keep `linera service` running
- Apps are immutable (create new instance to update)
