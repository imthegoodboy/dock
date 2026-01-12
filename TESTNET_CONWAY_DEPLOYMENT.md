# Complete Guide: Deploying to Testnet Conway

This guide will help you deploy your project to **Linera Testnet Conway** and address the judge's feedback about compilation and connectivity.

## 🎯 What the Judge's Feedback Means

The judge noted two main issues:
1. **Doesn't compile** - The project needs to build successfully
2. **Doesn't appear to connect to Testnet Conway** - The project must connect to the testnet, not a local network

## 📋 Prerequisites

Before starting, ensure you have:

- **Rust** (latest stable version)
- **Node.js** (v16 or higher)
- **Linera SDK** installed:
  ```bash
  cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
  ```
- **WASM target** installed:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```

## 🚀 Step-by-Step Deployment to Testnet Conway

### Step 1: Verify Linera Installation

```bash
# Check Linera version
linera --version

# Should show version 0.15.7 or compatible
```

### Step 2: Set Up Wallet for Testnet Conway

```bash
# Set environment variables (Linux/Mac/WSL)
export LINERA_WALLET="$HOME/.config/wallet.json"
export LINERA_KEYSTORE="$HOME/.config/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"

# On Windows PowerShell:
$env:LINERA_WALLET = "$HOME\.config\wallet.json"
$env:LINERA_KEYSTORE = "$HOME\.config\keystore.json"
$env:LINERA_STORAGE = "rocksdb:$HOME\.config\wallet.db"

# Create config directory if it doesn't exist
mkdir -p ~/.config  # Linux/Mac/WSL
# or
New-Item -ItemType Directory -Force -Path "$HOME\.config"  # Windows PowerShell
```

### Step 3: Initialize Wallet (First Time Only)

```bash
# Initialize wallet with Testnet Conway faucet
linera wallet init --faucet https://faucet.testnet-conway.linera.net
```

This will:
- Create wallet files
- Generate a key pair
- Display your wallet information

**Save the output!** You'll need:
- Your **Chain ID** (64-character hex string)
- Your **Owner ID** (hex string)

### Step 4: Request a Chain from Testnet Conway

```bash
# Request a new chain from Testnet Conway
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
```

This will:
- Request a new microchain on Testnet Conway
- Fund your chain with test tokens
- Return your Chain ID and Owner ID

**Save these values!**

### Step 5: Verify Wallet Setup

```bash
# Show wallet information
linera wallet show
```

You should see:
- Your Chain ID
- Your Owner ID
- Any existing applications

### Step 6: Build the Project

**IMPORTANT**: Make sure you're in your project directory.

```bash
# Navigate to your project root
cd /path/to/your/project

# Build for WebAssembly target
cargo build --release --target wasm32-unknown-unknown
```

This may take 5-10 minutes the first time. When complete, you should have:
- `target/wasm32-unknown-unknown/release/gm_contract.wasm`
- `target/wasm32-unknown-unknown/release/gm_service.wasm`

**If compilation fails:**
- Check Rust version: `rustc --version` (should be 1.70+)
- Check WASM target: `rustup target list | grep wasm32-unknown-unknown`
- Review error messages and fix any code issues

### Step 7: Publish Modules to Testnet Conway

```bash
# Publish both contract and service modules
# This will upload to Testnet Conway
MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)

# Save the Module ID
echo "Module ID: $MODULE_ID"
echo "export MODULE_ID=$MODULE_ID" >> ~/.bashrc  # Linux/Mac/WSL
```

**Save the Module ID!** It will look like: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`

### Step 8: Create Application on Testnet Conway

```bash
# Get your Chain ID (from Step 3 or Step 5)
CHAIN_ID=$(linera wallet show | grep -oP 'e[0-9a-f]{63}' | head -1)

# Create application instance on Testnet Conway
APP_ID=$(linera create-application "$MODULE_ID" "$CHAIN_ID" --json-argument '{}')

# Save the Application ID
echo "Application ID: $APP_ID"
echo "export APP_ID=$APP_ID" >> ~/.bashrc  # Linux/Mac/WSL
```

**Save the Application ID!** It will look like: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`

### Step 9: Verify Deployment

```bash
# Query your application to verify it's on-chain
linera query-application "$APP_ID" "$CHAIN_ID"

# Should return application state (even if empty)
```

If this works, your application is successfully deployed to Testnet Conway!

### Step 10: Start Linera Service (Connected to Testnet Conway)

The Linera service connects to Testnet Conway automatically when your wallet is configured for it.

```bash
# Make sure environment variables are set
export LINERA_WALLET="$HOME/.config/wallet.json"
export LINERA_KEYSTORE="$HOME/.config/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.config/wallet.db"

# Start the service (this connects to Testnet Conway)
linera service --port 8080
```

**Keep this terminal open!** The service must keep running.

The service will:
- Connect to Testnet Conway
- Provide GraphQL API at `http://localhost:8080`
- Serve your application

### Step 11: Set Up Frontend Environment

```bash
# Navigate to frontend directory
cd web-frontend

# Create .env file with your deployment info
cat > .env << EOF
VITE_CHAIN_ID=YOUR_CHAIN_ID_HERE
VITE_APP_ID=YOUR_APP_ID_HERE
VITE_OWNER_ID=YOUR_OWNER_ID_HERE
VITE_PORT=8080
VITE_HOST=localhost
EOF

# Replace the placeholders with your actual values from Steps 3-8
```

**Edit the .env file** with your actual values:
- `VITE_CHAIN_ID` - Your Chain ID
- `VITE_APP_ID` - Your Application ID
- `VITE_OWNER_ID` - Your Owner ID
- `VITE_PORT` - 8080 (default)
- `VITE_HOST` - localhost (for local service)

### Step 12: Install Frontend Dependencies (If Needed)

```bash
# Make sure you're in web-frontend directory
cd web-frontend

# Install dependencies (first time only)
npm install
```

### Step 13: Start Frontend Development Server

```bash
# Start the frontend (in a new terminal)
cd web-frontend
npm run dev
```

This will start the frontend on `http://localhost:3000`

### Step 14: Access Your Application

Open your browser and navigate to:

```
http://localhost:3000/<YOUR_CHAIN_ID>?app=<YOUR_APP_ID>&owner=<YOUR_OWNER_ID>&port=8080
```

Replace with your actual values:
- `<YOUR_CHAIN_ID>` - From Step 3
- `<YOUR_APP_ID>` - From Step 8
- `<YOUR_OWNER_ID>` - From Step 3

### Step 15: Verify Connection to Testnet Conway

1. **Check Service Logs**: In the terminal running `linera service`, you should see logs indicating it's connected to Testnet Conway.

2. **Check Browser Console**: Open browser DevTools (F12) and check for:
   - Successful GraphQL connections
   - No network errors
   - Application loading correctly

3. **Test Functionality**: Try using your application features to ensure everything works.

4. **Verify On-Chain**: 
   ```bash
   linera query-application "$APP_ID" "$CHAIN_ID"
   ```
   Should return updated state after using the app.

## 🔍 Troubleshooting

### Issue: "Doesn't compile"

**Solutions:**
1. **Check Rust version**:
   ```bash
   rustc --version
   # Should be 1.70 or higher
   ```

2. **Update Rust**:
   ```bash
   rustup update stable
   ```

3. **Check dependencies**:
   ```bash
   cargo build --release --target wasm32-unknown-unknown 2>&1 | tee build.log
   # Review build.log for specific errors
   ```

4. **Clean and rebuild**:
   ```bash
   cargo clean
   cargo build --release --target wasm32-unknown-unknown
   ```

### Issue: "Doesn't connect to Testnet Conway"

**Solutions:**
1. **Verify wallet is configured for Testnet Conway**:
   ```bash
   linera wallet show
   # Should show your chain information
   ```

2. **Check faucet URL is correct**:
   - Use: `https://faucet.testnet-conway.linera.net`
   - NOT: `http://localhost:8080` or local network URLs

3. **Verify environment variables are set**:
   ```bash
   echo $LINERA_WALLET
   echo $LINERA_KEYSTORE
   echo $LINERA_STORAGE
   ```

4. **Check service is running**:
   ```bash
   # Test if service is accessible
   curl http://localhost:8080/chains/YOUR_CHAIN_ID/applications/YOUR_APP_ID
   ```

5. **Verify application is deployed**:
   ```bash
   linera query-application "$APP_ID" "$CHAIN_ID"
   ```

### Issue: Frontend can't connect

**Solutions:**
1. **Verify service is running**: `linera service --port 8080` must be running
2. **Check URLs**: Ensure Chain ID, App ID, and Owner ID are correct
3. **Check browser console**: Look for specific error messages
4. **Test GraphQL endpoint directly**:
   ```bash
   curl -X POST http://localhost:8080/chains/YOUR_CHAIN_ID/applications/YOUR_APP_ID \
     -H "Content-Type: application/json" \
     -d '{"query": "{ __typename }"}'
   ```

## ✅ Checklist for Submission

Before submitting to the wavehack, ensure:

- [ ] Project compiles successfully (`cargo build --release --target wasm32-unknown-unknown`)
- [ ] Modules published to Testnet Conway (have Module ID)
- [ ] Application created on Testnet Conway (have Application ID)
- [ ] `linera query-application` returns application state
- [ ] Service runs and connects to Testnet Conway
- [ ] Frontend connects to service and loads application
- [ ] Application functionality works correctly
- [ ] All environment variables configured correctly
- [ ] README includes deployment instructions
- [ ] Demo URL provided (if hosting frontend publicly)

## 📝 Quick Reference

**Save these values from deployment:**
- Chain ID: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`
- Owner ID: `a1b2c3d4e5f6...`
- Module ID: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`
- Application ID: `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`

**Essential Commands:**
```bash
# Build
cargo build --release --target wasm32-unknown-unknown

# Publish
linera publish-module target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm

# Create App
linera create-application <MODULE_ID> <CHAIN_ID> --json-argument '{}'

# Query
linera query-application <APP_ID> <CHAIN_ID>

# Run Service
linera service --port 8080

# Show Wallet
linera wallet show
```

## 🌐 For Public Demo (Optional)

If you want to host your frontend publicly for the demo:

1. **Build frontend for production**:
   ```bash
   cd web-frontend
   npm run build
   ```

2. **Host the build folder** on a service like:
   - Vercel
   - Netlify
   - GitHub Pages
   - Your own server

3. **Update service URL** if hosting service separately

4. **Note**: The `linera service` must still be running and accessible for the demo to work.

## 🎯 Key Differences: Local vs Testnet Conway

| Aspect | Local Network | Testnet Conway |
|--------|---------------|----------------|
| Faucet URL | `http://localhost:8080` | `https://faucet.testnet-conway.linera.net` |
| Network | Local only | Public testnet |
| Persistence | Temporary | Persistent |
| Access | Only your machine | Publicly accessible |
| Purpose | Development | Testing & Submission |

**For Wavehack Submission**: You MUST use Testnet Conway, not local network!

---

## 📞 Getting Help

If you encounter issues:

1. **Check Linera Documentation**: https://linera.dev
2. **Join Linera Discord**: For community support
3. **Review Error Messages**: They often contain helpful information
4. **Check Wallet Status**: `linera wallet show`
5. **Verify Network Connection**: Testnet requires internet access

---

**Good luck with your submission! 🚀**

Once deployed, your application will be running on Testnet Conway and ready for the judges to review.
