# Next Steps: Running Your Snapmessage App

Now that Linera is installed, let's set up and run your app! 🚀

---

## Step 1: Navigate to Your Project

```bash
# Navigate to your project directory
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# OR if you copied it to WSL home (better performance)
cd ~/gmic-buildathon
```

---

## Step 2: Set Up Wallet (First Time Only)

### 2.1 Set Environment Variables

```bash
# Set Linera environment variables
export LINERA_WALLET="$HOME/.local/share/linera/wallet.json"
export LINERA_KEYSTORE="$HOME/.local/share/linera/keystore.json"
export LINERA_STORAGE="rocksdb:$HOME/.local/share/linera/wallet.db"

# Create directory if it doesn't exist
mkdir -p ~/.local/share/linera
```

**Optional: Add to ~/.bashrc to make permanent:**
```bash
echo 'export LINERA_WALLET="$HOME/.local/share/linera/wallet.json"' >> ~/.bashrc
echo 'export LINERA_KEYSTORE="$HOME/.local/share/linera/keystore.json"' >> ~/.bashrc
echo 'export LINERA_STORAGE="rocksdb:$HOME/.local/share/linera/wallet.db"' >> ~/.bashrc
source ~/.bashrc
```

### 2.2 Initialize Wallet

```bash
# Initialize wallet with testnet faucet
linera wallet init --faucet https://faucet.testnet-conway.linera.net
```

This will:
- Create wallet files
- Generate a key pair
- Print your wallet information

### 2.3 Request Test Chain

```bash
# Request a test chain (get free test tokens)
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
```

### 2.4 View Wallet Info (SAVE THESE VALUES!)

```bash
# Show wallet information
linera wallet show
```

**Save these values:**
- **Chain ID**: A long hexadecimal string (like `e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650`)
- **Owner ID**: A hexadecimal string (like `a1b2c3d4e5f6...`)

You'll need these later!

---

## Step 3: Build Your Contract

```bash
# Make sure you're in the project directory
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# Build the contract for WebAssembly
cargo build --release --target wasm32-unknown-unknown
```

This will take a few minutes. When done, you'll have:
- `target/wasm32-unknown-unknown/release/gm_contract.wasm`
- `target/wasm32-unknown-unknown/release/gm_service.wasm`

---

## Step 4: Publish Module

```bash
# Publish both contract and service modules
MODULE_ID=$(linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)

# Save the Module ID
echo "Module ID: $MODULE_ID"
echo "export MODULE_ID=$MODULE_ID" >> ~/.bashrc
```

**Save the Module ID!** It will look like: `f1a2b3c4d5e6f7...`

---

## Step 5: Create Application

```bash
# Get your Chain ID (from Step 2.4)
# Replace <CHAIN_ID> with your actual Chain ID

CHAIN_ID=$(linera wallet show | grep -oP 'e[0-9a-f]{63}' | head -1)
echo "Using Chain ID: $CHAIN_ID"

# Create application instance
APP_ID=$(linera create-application "$MODULE_ID" "$CHAIN_ID" --json-argument '{}')

# Save the Application ID
echo "Application ID: $APP_ID"
echo "export APP_ID=$APP_ID" >> ~/.bashrc
```

**Save the Application ID!** It will look like: `x1y2z3a4b5c6...`

---

## Step 6: Run the Application

### Terminal 1: Start Linera Service

```bash
# Start the Linera service (runs your smart contract)
linera service --port 8080
```

**Keep this terminal open!** The service must keep running.

### Terminal 2: Start Frontend

Open a **new terminal** (keep service running):

```bash
# Navigate to frontend directory
cd /mnt/c/Users/parth/Desktop/gmic-buildathon/web-frontend

# Install dependencies (first time only)
npm install

# Start development server
npm run dev
```

This usually runs on `http://localhost:3000`

---

## Step 7: Access Your Application

Open your browser and navigate to:

```
http://localhost:3000/<CHAIN_ID>?app=<APP_ID>&owner=<OWNER_ID>&port=8080
```

**Replace:**
- `<CHAIN_ID>` - Your Chain ID from Step 2.4
- `<APP_ID>` - Your Application ID from Step 5
- `<OWNER_ID>` - Your Owner ID from Step 2.4

**Example:**
```
http://localhost:3000/e476187f6ddfeb9d588c7b45d3df334d5501d6499b3f9ad5595cae86cce16a650?app=x1y2z3a4b5c6d7e8f9&owner=a1b2c3d4e5f6g7h8i9j0&port=8080
```

---

## Alternative: Use the run.bash Script

If you prefer an automated approach, you can use the provided script:

**Note:** The script expects to be in a linera-protocol workspace. For standalone use, follow the steps above.

---

## Quick Verification Checklist

✅ **Linera installed**: `linera --version` works  
✅ **Wallet initialized**: `linera wallet show` shows your chain  
✅ **Contract built**: WASM files exist in `target/wasm32-unknown-unknown/release/`  
✅ **Module published**: Have Module ID  
✅ **Application created**: Have Application ID  
✅ **Service running**: `linera service` is running in Terminal 1  
✅ **Frontend running**: `npm run dev` is running in Terminal 2  
✅ **App accessible**: Can open URL in browser  

---

## Verify App is On-Chain

### Method 1: Check Wallet
```bash
linera wallet show
# Look for your Application ID in the output
```

### Method 2: Query Application
```bash
linera query-application <APP_ID> <CHAIN_ID>
# Returns app state if on-chain
```

### Method 3: Test GraphQL
```bash
curl -X POST http://localhost:8080 \
  -H "Content-Type: application/json" \
  -d '{"query": "{ messages { content timestamp } }"}'
# If you get a response, app is on-chain!
```

---

## Common Issues & Solutions

### Issue: "Chain not found"
**Solution:** Make sure you're using the correct Chain ID from `linera wallet show`

### Issue: "Module not found"
**Solution:** 
```bash
# Check if WASM files exist
ls -la target/wasm32-unknown-unknown/release/gm_*.wasm

# Rebuild if needed
cargo build --release --target wasm32-unknown-unknown
```

### Issue: Frontend can't connect
**Solution:**
1. Make sure `linera service` is running in Terminal 1
2. Check if port 8080 is accessible: `curl http://localhost:8080`
3. Verify URL has correct Chain ID, App ID, Owner ID, and port

### Issue: "Permission denied" for wallet
**Solution:**
```bash
# Fix permissions
chmod -R 755 ~/.local/share/linera/
```

---

## Next Steps After Running

1. **Test the app**: Try sending messages, updating profile, etc.
2. **Check logs**: Look at Terminal 1 for service logs
3. **Make changes**: Edit code, rebuild, publish new module
4. **Create new app instance**: Use new Module ID to create updated app

---

## Important Notes

- **Keep Terminal 1 open**: `linera service` must keep running
- **Apps are immutable**: To update, create a new application instance
- **Save your IDs**: Chain ID, Owner ID, Module ID, Application ID
- **Testnet only**: This is for testing - use testnet faucet for free tokens

---

## Quick Reference Commands

```bash
# Wallet
linera wallet init --faucet https://faucet.testnet-conway.linera.net
linera wallet request-chain --faucet https://faucet.testnet-conway.linera.net
linera wallet show

# Build
cargo build --release --target wasm32-unknown-unknown

# Publish
MODULE_ID=$(linera publish-module target/wasm32-unknown-unknown/release/gm_{contract,service}.wasm)

# Create App
APP_ID=$(linera create-application $MODULE_ID $CHAIN_ID --json-argument '{}')

# Run
linera service --port 8080  # Terminal 1
cd web-frontend && npm run dev  # Terminal 2
```

---

**You're ready to go!** Follow these steps and your Snapmessage app will be running! 🎉
