#!/bin/sh
# Setup git hooks for development

# Create .githooks directory if it doesn't exist
mkdir -p .githooks

# Create pre-commit hook
cat > .githooks/pre-commit << 'EOF'
#!/bin/sh
# Pre-commit hook - runs formatting and linting checks

set -e

echo "Running pre-commit checks..."

# Check formatting
echo "Checking formatting..."
cargo fmt --all -- --check
if [ $? -ne 0 ]; then
    echo "Formatting check failed. Run 'cargo fmt' to fix."
    exit 1
fi

# Run clippy
echo "Running clippy..."
cargo clippy --all-targets --all-features -- -D warnings
if [ $? -ne 0 ]; then
    echo "Clippy found issues. Please fix them before committing."
    exit 1
fi

echo "Pre-commit checks passed!"
EOF

chmod +x .githooks/pre-commit

# Configure git to use the hooks
git config core.hooksPath .githooks

echo "Git hooks configured! Pre-commit hook will run cargo fmt and clippy."
