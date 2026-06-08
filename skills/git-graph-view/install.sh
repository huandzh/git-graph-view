#!/bin/sh
# git-graph-view Install Script (Unix)
# Run: chmod +x install.sh && ./install.sh

set -e

REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
TARGET_DIR="${HOME}/.local/bin"

echo "Building git-graph..."
cd "$REPO_ROOT"
cargo build --release

mkdir -p "$TARGET_DIR"
cp "$REPO_ROOT/target/release/git-graph" "$TARGET_DIR/git-graph"
echo "Installed to $TARGET_DIR/git-graph"

# Add to PATH if not already
case ":$PATH:" in
    *:"$TARGET_DIR":*) ;;
    *)
        echo "export PATH=\"\$PATH:$TARGET_DIR\"" >> "$HOME/.profile"
        echo "Added $TARGET_DIR to PATH in ~/.profile"
        echo "Run 'source ~/.profile' or restart your shell"
        ;;
esac

echo "Done! Run 'git-graph --help' to verify."