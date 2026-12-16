# gtm COPR spec. COPR builds run offline, so crates are vendored
# into Source1 by .copr/Makefile at SRPM creation time.

# Release profile has strip = "symbols"; nothing for debuginfo to extract.
%global debug_package %{nil}

# gtm client features.
%global cargo_features gtm/mpris,gtm/pulseaudio

Name:           gtm
Version:        0.2.99
Release:        1%{?dist}
Summary:        Feature rich terminal audio player with a background daemon

# After the first successful build, put the combined license expression from
# LICENSE.dependencies / %%cargo_license_summary here.
License:        GPL-3.0-only
URL:            https://github.com/craftty-org/gtm
Source0:        %{url}/archive/refs/tags/v%{version}.tar.gz#/%{name}-%{version}.tar.gz
# Created by .copr/Makefile (cargo vendor)
Source1:        %{name}-%{version}-vendor.tar.xz

ExclusiveArch:  %{rust_arches}

BuildRequires:  cargo-rpm-macros >= 24
BuildRequires:  gcc
BuildRequires:  cmake
BuildRequires:  pkgconfig
# rodio / cpal audio output
BuildRequires:  pkgconfig(alsa)
# symphonia-adapter-libopus
BuildRequires:  pkgconfig(opus)
Requires:       gtmd

%description
gtm is a feature rich terminal audio player (TUI/CLI client) with MPRIS
integration and YouTube and Spotify support.

This package provides the gtm TUI/CLI and pulls in the gtmd daemon.

%prep
%autosetup -n %{name}-%{version} -a1
%cargo_prep -v vendor

%build
export RUSTFLAGS="%{build_rustflags}"
# Upstream uses fat LTO + codegen-units=1, which can exhaust RAM/time on COPR
# builders with ~950 crates. Relax it for the package build.
export CARGO_PROFILE_RELEASE_LTO=thin
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
%{__cargo} build %{__cargo_common_opts} --offline --release \
    -p gtm --features %{cargo_features}
%{cargo_license_summary}
%{cargo_license} > LICENSE.dependencies
%{cargo_vendor_manifest}

%install
install -Dpm 0755 target/release/gtm  %{buildroot}%{_bindir}/gtm

%files
%license LICENSE
%license LICENSE.dependencies
%license cargo-vendor.txt
%doc README.md
%{_bindir}/gtm

%changelog
* Sun Dec 13 2026 Your Name <you@example.com> - 0.3.0-1
- Initial COPR package
