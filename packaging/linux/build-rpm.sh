#!/bin/sh
# Build the .rpm package. Run from the repository root:
#   packaging/linux/build-rpm.sh VERSION PROGRAM OUTPUT.rpm HOMEPAGE
# PROGRAM is the built edit-cbm binary. Needs rpmbuild (the "rpm" package
# on Debian and Ubuntu). The files are the same as build-deb.sh installs.
set -e
version=$1 program=$2 out=$3 homepage=$4
case $out in /*) ;; *) out=$PWD/$out ;; esac
stage=$(mktemp -d)
top=$(mktemp -d)
trap 'rm -rf "$stage" "$top"' EXIT

install -D -m 755 "$program" "$stage/usr/bin/edit-cbm"
install -D -m 644 packaging/linux/edit-cbm.desktop \
    "$stage/usr/share/applications/edit-cbm.desktop"
for size in 16 32 48 64 128 256 512; do
    install -D -m 644 "assets/icons/edit-cbm-$size.png" \
        "$stage/usr/share/icons/hicolor/${size}x${size}/apps/edit-cbm.png"
done
# The Pet Me fonts the characters are drawn from (the program looks in
# /usr/share/edit-cbm/assets/fonts/Pet-Me).
for f in assets/fonts/Pet-Me/*; do
    install -D -m 644 "$f" "$stage/usr/share/edit-cbm/assets/fonts/Pet-Me/$(basename "$f")"
done
doc="$stage/usr/share/doc/edit-cbm"
install -D -m 644 LICENSE "$doc/LICENSE"
install -m 644 README.md apps/edit-cbm/THIRD_PARTY.txt "$doc/"
install -m 644 assets/fonts/ui/OFL.txt "$doc/Noto Sans OFL.txt"
install -m 644 assets/fonts/Pet-Me/FreeLicense.txt "$doc/Pet Me FreeLicense.txt"
# Example files (the program looks in /usr/share/edit-cbm/samples).
for f in samples/*; do
    install -D -m 644 "$f" "$stage/usr/share/edit-cbm/samples/$(basename "$f")"
done

mkdir -p "$top/SPECS"
cat > "$top/SPECS/edit-cbm.spec" <<SPEC
Name:       edit-cbm
Version:    $version
Release:    1
Summary:    Text editor for Commodore PETSCII and BASIC files
License:    GPL-3.0-or-later
URL:        $homepage
BuildArch:  x86_64
AutoReqProv: no

# The binary is built already: no debug package, no stripping.
%global debug_package %{nil}
%global __os_install_post %{nil}

%description
Edit CBM edits Commodore text and tokenized BASIC programs (C64, C128,
VIC-20 and PET), and reads and writes files inside D64, D71 and D81
disk images.

%install
mkdir -p %{buildroot}
cp -a "$stage"/. %{buildroot}/

%files
/usr/bin/edit-cbm
/usr/share/applications/edit-cbm.desktop
/usr/share/icons/hicolor/*/apps/edit-cbm.png
/usr/share/edit-cbm
/usr/share/doc/edit-cbm

%post
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || :
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || :

%postun
command -v update-desktop-database >/dev/null && update-desktop-database -q /usr/share/applications || :
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t /usr/share/icons/hicolor 2>/dev/null || :
SPEC

rpmbuild -bb --quiet --define "_topdir $top" \
    --define "_binary_payload w19.xzdio" "$top/SPECS/edit-cbm.spec"
cp "$top"/RPMS/*/edit-cbm-*.rpm "$out"
