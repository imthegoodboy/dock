# Fix: "failed to find a workspace root" Error

## Problem

You're getting this error:
```
error: failed to parse manifest at `/mnt/c/Users/parth/Desktop/gmic-buildathon/Cargo.toml`
Caused by:
  error inheriting `async-graphql` from workspace root manifest's `workspace.dependencies.async-graphql`
Caused by:
  failed to find a workspace root
```

## Cause

Your `Cargo.toml` uses workspace dependencies (`.workspace = true`), which means the project needs to be part of the `linera-protocol` workspace.

## Solution: Build from Workspace Context

### Step 1: Add Project to Workspace (One-time setup)

You need to create a symlink or copy your project into the `linera-protocol/examples/` directory.

```bash
# Navigate to linera-protocol examples directory
cd ~/linera-protocol/examples

# Create a symlink to your project
ln -s /mnt/c/Users/parth/Desktop/gmic-buildathon gmic-buildathon

# OR copy the project (slower but more reliable)
# cp -r /mnt/c/Users/parth/Desktop/gmic-buildathon gmic-buildathon
```

### Step 2: Add to Workspace Members

Edit `~/linera-protocol/examples/Cargo.toml` and add `gmic-buildathon` to the members list:

```bash
# Edit the workspace file
nano ~/linera-protocol/examples/Cargo.toml
# OR
code ~/linera-protocol/examples/Cargo.toml
```

Find the `[workspace]` section and add `gmic-buildathon` to the members:

```toml
[workspace]
members = [
    # ... existing members ...
    "gmic-buildathon",
]
```

Also add it to `[workspace.dependencies]` if needed (check if `gm` is already there):

```toml
[workspace.dependencies]
# ... existing dependencies ...
gm = { path = "./gmic-buildathon" }
```

### Step 3: Build from Workspace Directory

```bash
# Navigate to linera-protocol directory
cd ~/linera-protocol

# Build your project from workspace context
cargo build --release --target wasm32-unknown-unknown -p gm

# The WASM files will be in:
# ~/linera-protocol/target/wasm32-unknown-unknown/release/gm_contract.wasm
# ~/linera-protocol/target/wasm32-unknown-unknown/release/gm_service.wasm
```

### Step 4: Publish Module

```bash
# Make sure wallet is set (from your network output)
export LINERA_WALLET="/tmp/.tmpdZXE8B/wallet_0.json"
export LINERA_KEYSTORE="/tmp/.tmpdZXE8B/keystore_0.json"
export LINERA_STORAGE="rocksdb:/tmp/.tmpdZXE8B/client_0.db"

# Publish from workspace directory
cd ~/linera-protocol
MODULE_ID=$(~/linera-protocol/target/debug/linera publish-module \
    target/wasm32-unknown-unknown/release/gm_contract.wasm \
    target/wasm32-unknown-unknown/release/gm_service.wasm)

echo "Module ID: $MODULE_ID"
```

---

## Alternative: Use the run.bash Script

The `run.bash` script handles workspace setup automatically:

```bash
# Make sure you're in the project directory
cd /mnt/c/Users/parth/Desktop/gmic-buildathon

# The script expects linera-protocol to be at ../../ (two directories up)
# So structure should be:
# ~/linera-protocol/
# ~/something/gmic-buildathon/

# If your structure is different, you may need to adjust the script
# OR use Option 1 above

# Run the script (adjust LINERA_DIR path if needed)
bash run.bash
```

---

## Quick Fix Script

Here's a quick script to set everything up:

```bash
#!/bin/bash
set -e

# Set paths
PROJECT_DIR="/mnt/c/Users/parth/Desktop/gmic-buildathon"
LINERA_DIR="$HOME/linera-protocol"
EXAMPLES_DIR="$LINERA_DIR/examples"

echo "=== Setting up workspace ==="

# Step 1: Create symlink in examples
cd "$EXAMPLES_DIR"
if [ ! -e "gmic-buildathon" ]; then
    echo "Creating symlink..."
    ln -s "$PROJECT_DIR" gmic-buildathon
    echo "✓ Symlink created"
else
    echo "✓ Symlink already exists"
fi

# Step 2: Add to workspace members (if not already)
if ! grep -q '"gmic-buildathon"' "$EXAMPLES_DIR/Cargo.toml"; then
    echo "Adding to workspace members..."
    # This is a simple approach - you may need to edit manually
    sed -i '/^members = \[/,/^]$/ s/^]$/    "gmic-buildathon",\n]/' "$EXAMPLES_DIR/Cargo.toml"
    echo "✓ Added to workspace members"
else
    echo "✓ Already in workspace members"
fi

# Step 3: Build
echo "Building project..."
cd "$LINERA_DIR"
cargo build --release --target wasm32-unknown-unknown -p gm

echo ""
echo "=== Build Complete! ==="
echo "WASM files are in: $LINERA_DIR/target/wasm32-unknown-unknown/release/"
ls -lh "$LINERA_DIR/target/wasm32-unknown-unknown/release/gm_*.wasm"
```

Save this as `setup-workspace.sh`, make it executable, and run:

```bash
chmod +x setup-workspace.sh
./setup-workspace.sh
```

---

## Verification

After setup, verify it works:

```bash
cd ~/linera-protocol
cargo build --release --target wasm32-unknown-unknown -p gm

# Should build successfully!
```

Then check WASM files:

```bash
ls -lh ~/linera-protocol/target/wasm32-unknown-unknown/release/gm_*.wasm
```

---

## Important Notes

1. **Symlink vs Copy**: Symlink is faster and updates automatically. Copy is more reliable but requires re-copying on changes.

2. **Workspace Structure**: The project must be in `linera-protocol/examples/` directory (or symlinked there).

3. **Build Location**: Always build from `linera-protocol/` directory using `-p gm` flag.

4. **WASM Location**: Built files will be in `linera-protocol/target/`, not in your project directory.

---

## Next Steps

After building successfully:

1. Publish module (use paths from workspace)
2. Create application
3. Start service
4. Start frontend

See `RUN_WITH_LOCAL_NETWORK.md` for complete instructions!
