#!/bin/bash
set -e

# Quick fix script for workspace build error
# This sets up your project to build within the linera-protocol workspace

PROJECT_DIR="/mnt/c/Users/parth/Desktop/gmic-buildathon"
LINERA_DIR="$HOME/linera-protocol"
EXAMPLES_DIR="$LINERA_DIR/examples"

echo "=== Setting up workspace for build ==="
echo "Project: $PROJECT_DIR"
echo "Linera: $LINERA_DIR"

# Check if linera-protocol exists
if [ ! -d "$LINERA_DIR" ]; then
    echo "ERROR: linera-protocol directory not found at $LINERA_DIR"
    echo "Please make sure linera-protocol is cloned there"
    exit 1
fi

# Step 1: Create symlink in examples directory
cd "$EXAMPLES_DIR"
if [ -L "gmic-buildathon" ] || [ -d "gmic-buildathon" ]; then
    echo "✓ Project already linked/copied to examples/"
else
    echo "Creating symlink to examples directory..."
    ln -s "$PROJECT_DIR" gmic-buildathon
    echo "✓ Symlink created"
fi

# Step 2: Check if in workspace members
if grep -q '"gmic-buildathon"' "$EXAMPLES_DIR/Cargo.toml" 2>/dev/null; then
    echo "✓ Project already in workspace members"
else
    echo ""
    echo "⚠️  Project needs to be added to workspace members"
    echo "Please edit: $EXAMPLES_DIR/Cargo.toml"
    echo ""
    echo "Add 'gmic-buildathon' to the [workspace] members list:"
    echo ""
    echo "[workspace]"
    echo "members = ["
    echo "    # ... existing members ..."
    echo "    \"gmic-buildathon\","
    echo "]"
    echo ""
    echo "Press Enter after editing, or Ctrl+C to exit"
    read -r
fi

# Step 3: Build from workspace
echo ""
echo "Building project from workspace..."
cd "$LINERA_DIR"
cargo build --release --target wasm32-unknown-unknown -p gm

echo ""
echo "=== Build Complete! ==="
echo ""
echo "WASM files location:"
ls -lh "$LINERA_DIR/target/wasm32-unknown-unknown/release/gm_*.wasm"
echo ""
echo "Next steps:"
echo "1. Set wallet variables (from network output)"
echo "2. Publish module:"
echo "   cd $LINERA_DIR"
echo "   MODULE_ID=\$(~/linera-protocol/target/debug/linera publish-module \\"
echo "       target/wasm32-unknown-unknown/release/gm_contract.wasm \\"
echo "       target/wasm32-unknown-unknown/release/gm_service.wasm)"
echo "3. Create application and run (see RUN_WITH_LOCAL_NETWORK.md)"
