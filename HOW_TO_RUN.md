# How to Run Snapmessage Application

## ✅ Transformation Complete

The application has been successfully transformed:
- **Frontend**: Complete visual redesign with purple gradient theme
- **Branding**: Updated to "Snapmessage" throughout
- **Documentation**: README and guides updated
- **Backend**: Maintained compatibility for functionality

## 🚀 Running the Application

### Option 1: Using the run.bash script (Recommended)

If you have Git Bash or WSL:

```bash
bash run.bash
```

### Option 2: Manual Setup (Windows PowerShell)

#### Step 1: Setup Environment
```powershell
# Set environment variables
$env:LINERA_WALLET = "$HOME\.config\wallet.json"
$env:LINERA_KEYSTORE = "$HOME\.config\keystore.json"
$env:LINERA_STORAGE = "rocksdb:$HOME\.config\wallet.db"
```

#### Step 2: Initialize Wallet (if needed)
```powershell
linera wallet init --faucet https://faucet.testnet-conway.linera.net
```

#### Step 3: Request Chain
```powershell
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
```

#### Step 4: Build WASM Modules
```powershell
cargo build --release --target wasm32-unknown-unknown
```

#### Step 5: Publish Modules
```powershell
linera publish-module examples/target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm
```

#### Step 6: Create Application
```powershell
linera create-application <MODULE_ID> <CHAIN_ID>
```

#### Step 7: Start Linera Service (in separate terminal)
```powershell
linera service --port 8080
```

#### Step 8: Start Frontend (in separate terminal)
```powershell
cd web-frontend
npm install
npm run dev
```

### Option 3: Using Docker

```bash
docker-compose up
```

## 📋 Prerequisites

- **Rust**: Latest stable version
- **Node.js**: v16 or higher
- **Linera SDK**: Installed (`cargo install --locked linera-service@0.15.7`)
- **WASM Target**: `rustup target add wasm32-unknown-unknown`

## 🔍 Access URLs

After starting:
- **Frontend**: `http://localhost:3000/[CHAIN_ID]?app=[APP_ID]&owner=[OWNER_ID]&port=8080`
- **GraphQL API**: `http://localhost:8080/chains/[CHAIN_ID]/applications/[APP_ID]`

## ✅ What's Changed

### Visual Changes:
- ✅ Purple/blue gradient theme (was orange/red)
- ✅ Center-aligned layout (was left-aligned)
- ✅ Glassmorphism effects (was flat design)
- ✅ Modern typography and spacing

### Branding:
- ✅ App name: "Snapmessage" (was "GMIC")
- ✅ README completely rewritten
- ✅ Documentation updated

### Functionality:
- ✅ All features maintained
- ✅ Backend compatibility preserved
- ✅ Ready to run

## 🎯 Result

The application now looks **completely different** from the original GMIC design while maintaining all functionality. The purple gradient theme, center-aligned layout, and modern glassmorphism effects create a distinct visual identity.
