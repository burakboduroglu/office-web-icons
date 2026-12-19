# Security Policy

## Supported versions

Only the latest release is supported. Fixes ship as a new release; there are no
maintenance branches.

## What this tool touches

`office-web-icons` runs without administrator rights and only writes to the
current user's profile: `HKCU` registry keys and `%LOCALAPPDATA%\OfficeWebIcons`.
It does not use the network, does not touch `UserChoice` / `UserChoiceLatest`,
and does not install services or drivers. By default nothing runs in the background. Only the opt-in
`install --keep-order` mode registers a per-user sign-in entry
(`HKCU\...\Run\OfficeWebIconsOrder`) for its New-menu order keeper, and
`uninstall` removes it.

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Use a private GitHub Security Advisory: go to the
[Security tab](https://github.com/burakboduroglu/office-web-icons/security/advisories/new)
and open a private draft advisory.

A useful report includes what the issue is and where it lives, steps to
reproduce, and the impact you believe it has.

## Verifying a download

Every release asset is built by GitHub Actions from the tagged commit. Compare
the file with `SHA256SUMS.txt` from the same release, and verify the signed
build provenance:

```powershell
gh attestation verify .\office-web-icons.exe --repo burakboduroglu/office-web-icons
```

The executables are not code-signed, so SmartScreen may warn on first run.
