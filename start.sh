#!/bin/bash

# OpenIDE Startup Script
# This script starts the OpenIDE Desktop Application

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Print banner
echo -e "${BLUE}"
echo "==================================="
echo "        OpenIDE Desktop"
echo "==================================="
echo -e "${NC}"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust/Cargo is not installed${NC}"
    echo "Please install Rust from https://rustup.rs/"
    exit 1
fi

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ] || [ ! -d "crates" ]; then
    echo -e "${RED}Error: Not in OpenIDE project directory${NC}"
    echo "Please run this script from the OpenIDE root directory"
    exit 1
fi

# Check for Tauri CLI
if ! cargo tauri --version &> /dev/null 2>&1; then
    echo -e "${YELLOW}Installing Tauri CLI...${NC}"
    cargo install tauri-cli --version "^2.0.0" --locked
fi

echo -e "${BLUE}Starting OpenIDE Desktop Application...${NC}"
echo ""

# Build and run GUI (no dev server needed)
echo -e "${YELLOW}Launching GUI...${NC}"
cargo tauri dev --no-watch
