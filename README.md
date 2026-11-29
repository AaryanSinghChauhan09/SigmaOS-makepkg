# SigmaOS-makepkg

Package builder for SigmaOS, inspired by Arch Linux `makepkg`.

## Overview

`sigmaos-makepkg` builds packages from PKGBUILD-like specification files. It handles source downloading, dependency resolution, build execution, and package creation.

## Features

- **PKGBUILD-like specs**: Simplified package specification format
- **Dependency management**: Auto-install build dependencies with `--syncdeps`
- **Source handling**: Download and extract tarballs, zips, etc.
- **Build automation**: Execute `build()` and `package()` functions
- **Package creation**: Generate `.pkg.tar.zst` archives
- **Integration**: Works with `sigmaos-pm` and `sigmaos-pkg-solver`

## Usage

```bash
# Build package from PKGBUILD
sigmaos-makepkg PKGBUILD

# Install dependencies first
sigmaos-makepkg --syncdeps PKGBUILD

# Install after build
sigmaos-makepkg --syncdeps --install PKGBUILD

# Download sources only
sigmaos-makepkg --nobuild PKGBUILD

# Hold version after install
sigmaos-makepkg --install --hold PKGBUILD
```

## PKGBUILD Format

```bash
pkgname=example
pkgver=1.0.0
pkgrel=1
arch=("x86_64")
pkgdesc="Example package"
url="https://example.com"
license=("MIT")
depends=("libfoo" "libbar")
makedepends=("cmake" "gcc")
source=("https://example.com/example-1.0.0.tar.gz")

build() {
    cd "example-1.0.0"
    ./configure --prefix=/usr
    make
}

package() {
    cd "example-1.0.0"
    make DESTDIR="$pkgdir" install
}
```

## Options

| Option | Description |
|--------|-------------|
| `-s, --syncdeps` | Install build dependencies first |
| `-i, --install` | Install package after build |
| `-f, --force` | Overwrite existing package |
| `-o, --nobuild` | Download sources only |
| `-e, --noextract` | Do not extract sources |
| `-c, --clean` | Clean up work files after build |
| `--hold` | Hold package version after install |
| `--release` | Mark package as release build |

## Environment Variables

- `SRCDEST` - Source download directory (default: `/var/cache/sigmaos/makepkg/src`)
- `PKGDEST` - Package output directory
- `SRCPKGDEST` - Source package output directory
- `BUILDDIR` - Build directory (default: `/tmp/sigmaos-build`)

## See Also

- [[SigmaOS-pm]] - Package manager dispatcher
- [[SigmaOS-pkg-solver]] - Dependency solver
- [[SigmaOS-pacman]] - Arch package manager wrapper
- [[SigmaOS-yay]] - AUR helper
