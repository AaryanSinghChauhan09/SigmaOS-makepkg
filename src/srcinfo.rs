//! .SRCINFO generation — `makepkg --printsrcinfo` equivalent.
//!
//! Produces the machine-readable metadata AUR and devtools consume:
//! a `pkgbase` stanza followed by one `pkgname` stanza per package,
//! each carrying the full dependency/source/integrity metadata.

use crate::Pkgbuild;

/// Render a [`Pkgbuild`] as `.SRCINFO` content.
pub fn render_srcinfo(p: &Pkgbuild) -> String {
    let mut out = String::new();
    let base = p.pkgbase.clone().unwrap_or_else(|| p.pkgname.clone());
    out.push_str(&format!("pkgbase = {}\n", base));
    if !p.pkgdesc.is_empty() {
        out.push_str(&format!("\tpkgdesc = {}\n", p.pkgdesc));
    }
    out.push_str(&format!("\tpkgver = {}\n", p.pkgver));
    out.push_str(&format!("\tpkgrel = {}\n", p.pkgrel));
    if let Some(e) = p.epoch {
        out.push_str(&format!("\tepoch = {}\n", e));
    }
    if !p.url.is_empty() {
        out.push_str(&format!("\turl = {}\n", p.url));
    }
    for a in &p.arch {
        out.push_str(&format!("\tarch = {}\n", a.as_str()));
    }
    for l in &p.license {
        out.push_str(&format!("\tlicense = {}\n", l));
    }
    for g in &p.groups {
        out.push_str(&format!("\tgroups = {}\n", g));
    }
    for d in &p.depends {
        out.push_str(&format!("\tdepends = {}\n", d));
    }
    for d in &p.makedepends {
        out.push_str(&format!("\tmakedepends = {}\n", d));
    }
    for d in &p.checkdepends {
        out.push_str(&format!("\tcheckdepends = {}\n", d));
    }
    for (name, desc) in &p.optdepends {
        out.push_str(&format!("\toptdepends = {}: {}\n", name, desc));
    }
    for b in &p.backup {
        out.push_str(&format!("\tbackup = {}\n", b));
    }
    if let Some(i) = &p.install {
        out.push_str(&format!("\tinstall = {}\n", i));
    }
    // Options the .SRCINFO spec carries.
    let mut opts = Vec::new();
    if p.options.lto {
        opts.push("lto");
    }
    if p.options.docs {
        opts.push("docs");
    }
    if p.options.emptydirs {
        opts.push("emptydirs");
    }
    if p.options.zipman {
        opts.push("zipman");
    }
    if p.options.ccache {
        opts.push("ccache");
    }
    if p.options.staticlibs {
        opts.push("staticlibs");
    }
    for o in opts {
        out.push_str(&format!("\toptions = {}\n", o));
    }
    emit_sources(&mut out, p);
    out.push('\n');

    // One pkgname stanza per split package.
    for name in base.split_whitespace() {
        out.push_str(&format!("pkgname = {}\n", name));
        emit_sources(&mut out, p);
        out.push('\n');
    }
    out
}

/// Emit `source =` + integrity lines (indented one tab).
fn emit_sources(out: &mut String, p: &Pkgbuild) {
    for s in &p.source {
        out.push_str(&format!("\tsource = {}\n", s.url));
        if let Some(h) = &s.sha256 {
            out.push_str(&format!("\tsha256 = {}\n", h));
        }
        if let Some(h) = &s.sha512 {
            out.push_str(&format!("\tsha512 = {}\n", h));
        }
        if let Some(h) = &s.b2 {
            out.push_str(&format!("\tb2sums = {}\n", h));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn renders_pkgbase_and_pkgname_stanzas() {
        let text = r#"
pkgname="foo"
pkgver=1.0
pkgrel=1
arch=('x86_64')
license=('MIT')
source=("https://x/foo.tar.gz")
sha256sums=('0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef')
"#;
        let p = parse(text).unwrap();
        let srcinfo = render_srcinfo(&p);
        assert!(srcinfo.contains("pkgbase = foo"));
        assert!(srcinfo.contains("pkgname = foo"));
        assert!(srcinfo.contains("\tpkgver = 1.0"));
        assert!(srcinfo.contains("\tarch = x86_64"));
        assert!(srcinfo.contains("\tsource = https://x/foo.tar.gz"));
        assert!(srcinfo.contains("\tsha256 = 0123456789abcdef"));
    }

    #[test]
    fn single_pkgname_gets_one_stanza() {
        let text = r#"
pkgname="foo"
pkgbase="foobar"
pkgver=2.0
pkgrel=3
arch=('any')
license=('GPL')
"#;
        let p = parse(text).unwrap();
        let srcinfo = render_srcinfo(&p);
        assert!(srcinfo.contains("pkgbase = foobar"));
        assert!(srcinfo.contains("pkgname = foo"));
        assert_eq!(srcinfo.matches("pkgname = ").count(), 1);
        // pkgbase stanza precedes pkgname stanza
        assert!(srcinfo.find("pkgbase = foobar").unwrap() < srcinfo.find("pkgname = foo").unwrap());
    }

    #[test]
    fn deps_and_epoch_rendered() {
        let text = r#"
pkgname="foo"
pkgver=1.0
pkgrel=1
epoch=2
arch=('x86_64')
license=('MIT')
depends=('bar>=1.0')
optdepends=('baz: for extra')
"#;
        let p = parse(text).unwrap();
        let s = render_srcinfo(&p);
        assert!(s.contains("\tepoch = 2"));
        assert!(s.contains("\tdepends = bar>=1.0"));
        assert!(s.contains("\toptdepends = baz: for extra"));
    }
}
