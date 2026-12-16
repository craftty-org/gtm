# gtm RPM Spec — binary packaging of prebuilt release artifacts.
#
# Build (from the repository root, with a staged rootfs tree in ./stage):
#   rpmbuild -bb \
#     --define "_topdir $PWD/rpmbuild" \
#     --define "gtm_version <X.Y.Z>" \
#     --define "gtm_staging $PWD/stage" \
#     dist/rpm/gtm.spec
#
# The stage tree is a rootfs-style layout (usr/bin/gtm, usr/share/man/man1,
# ...) assembled by the release workflow.

%global debug_package %{nil}
%global _userunitdir %{_prefix}/lib/systemd/user

Name: gtm
Version: %{gtm_version}
Release: 1
Summary: gtm - feature rich and cross platform terminal audio player
License: GPL-3.0-only
URL: https://gtmd.dev
Requires: alsa-lib
Requires: gtmd

%description
gtm is a feature rich and cross platform terminal audio player with
background playback and YouTube/Spotify integration.

%install
cp -a %{gtm_staging}/. %{buildroot}/

%files
%{_datadir}/licenses/gtm/LICENSE
%{_bindir}/gtm
%{_mandir}/man1/gtm.1*
%{_datadir}/applications/gtm.desktop
%{_datadir}/icons/hicolor/scalable/apps/gtm.svg
%{_datadir}/bash-completion/completions/gtm
%{_datadir}/zsh/site-functions/_gtm
%{_datadir}/fish/vendor_completions.d/gtm.fish
%{_datadir}/elvish/lib/gtm.elv
%{_datadir}/powershell/Modules/gtm.ps1


%changelog
* %{gtm_changelog_date} prjctimg <prjctimg@outlook.com> - %{gtm_version}-1
- Initial binary package release
