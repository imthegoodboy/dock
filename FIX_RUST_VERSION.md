# Fix: "lock file version 4" Error

## Problem

You're getting this error:
```
error: failed to parse lock file at: ...
Caused by:
  lock file version `4` was found, but this version of Cargo does not understand this lock file
```

## Cause

Your Rust/Cargo version is too old. Linera SDK 0.15.7 requires Cargo 1.78.0 or newer (which supports lock file version 4).

## Solution

### Step 1: Update Rust to Latest Stable

```bash
# Update Rust toolchain
rustup update stable

# Set stable as default
rustup default stable

# Verify version (should show 1.78.0 or newer)
rustc --version
cargo --version
```

### Step 2: Retry Installation

```bash
# Now try installing Linera SDK again
cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
```

## Why This Happens

- **Cargo 1.75.0** (your current version): Supports lock file version 3 only
- **Cargo 1.78.0+**: Supports lock file version 4 (required by Linera SDK 0.15.7)

The Linera packages on crates.io were built with newer Cargo, so they use lock file version 4.

## Alternative: Install Without --locked (Not Recommended)

If you absolutely cannot update Rust, you can try:

```bash
# Install without --locked flag (may cause dependency conflicts)
cargo install linera-service@0.15.7 linera-storage-service@0.15.7
```

**Warning:** This may cause dependency version conflicts. Updating Rust is the recommended solution.

## Verify Your Version

```bash
# Check current version
cargo --version

# Should show something like:
# cargo 1.78.0 (or newer)
```

If it shows 1.75.0 or older, you MUST update.

## Complete Fix Command

```bash
# One-liner to fix everything
rustup update stable && rustup default stable && cargo install --locked linera-service@0.15.7 linera-storage-service@0.15.7
```

---

**Note:** Linera SDK 0.15.7 works fine with Rust 1.78.0+. The "only supports 1.75.0" information you read might be outdated or referring to a different version of Linera.
