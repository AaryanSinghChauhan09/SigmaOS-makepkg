#!/bin/bash
# tools-sigmaos.sh - Interconnect tool for SigmaOS-makepkg
# Provides integration with other SigmaOS components.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

usage() {
    cat <<EOF
Usage: tools-sigmaos.sh <command> [args]

Commands:
  info        Show component information
  build       Build a package from PKGBUILD
  install     Build and install a package
  deps        Show package dependencies
  check       Check PKGBUILD syntax
  peers       List peer components
  link        Link with peer components
  status      Show component status
  sync        Sync with peer components

Examples:
  tools-sigmaos.sh info
  tools-sigmaos.sh build PKGBUILD
  tools-sigmaos.sh install --syncdeps PKGBUILD
  tools-sigmaos.sh deps PKGBUILD
EOF
}

case "${1:-}" in
    info)
        echo "Component: SigmaOS-makepkg"
        echo "Kind: tool"
        echo "Version: 0.1.0"
        echo "Provides: package-build, pkgbuild, makepkg"
        echo "Depends: sigmaos-pm, sigmaos-pkg-solver"
        ;;
    build)
        shift
        "$SCRIPT_DIR/sigmaos-makepkg" "$@"
        ;;
    install)
        shift
        "$SCRIPT_DIR/sigmaos-makepkg" --install "$@"
        ;;
    deps)
        shift
        # Extract dependencies from PKGBUILD
        if [[ -f "$1" ]]; then
            grep -E "^(depends|makedepends)=" "$1" || echo "No dependencies found"
        else
            echo "Usage: tools-sigmaos.sh deps <PKGBUILD>"
        fi
        ;;
    check)
        shift
        # Basic PKGBUILD validation
        if [[ -f "$1" ]]; then
            required_vars=("pkgname" "pkgver" "arch")
            for var in "${required_vars[@]}"; do
                if ! grep -q "^${var}=" "$1"; then
                    echo "ERROR: Missing required variable: $var"
                    exit 1
                fi
            done
            echo "PKGBUILD syntax OK"
        else
            echo "Usage: tools-sigmaos.sh check <PKGBUILD>"
        fi
        ;;
    peers)
        echo "Peer components:"
        echo "  - SigmaOS-pm (package manager dispatcher)"
        echo "  - SigmaOS-pkg-solver (dependency solver)"
        echo "  - SigmaOS-pacman (Arch PM wrapper)"
        echo "  - SigmaOS-yay (AUR helper)"
        ;;
    link)
        echo "Linking with peers..."
        # Verify peer components exist
        for peer in sigmaos-pm sigmaos-pkg-solver; do
            if command -v "$peer" &>/dev/null || [[ -f "/usr/local/bin/$peer" ]]; then
                echo "  ✓ $peer found"
            else
                echo "  ✗ $peer not found"
            fi
        done
        ;;
    status)
        echo "SigmaOS-makepkg status:"
        echo "  Script: $SCRIPT_DIR/sigmaos-makepkg"
        echo "  Executable: $(test -x "$SCRIPT_DIR/sigmaos-makepkg" && echo yes || echo no)"
        echo "  PKGBUILD parser: ready"
        echo "  Source downloader: ready"
        echo "  Package builder: ready"
        ;;
    sync)
        echo "Syncing with peers..."
        # Update package cache
        if command -v pacman &>/dev/null; then
            sudo pacman -Sy
        fi
        ;;
    *)
        usage
        exit 1
        ;;
esac
