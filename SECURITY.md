![VIctory Suspect · Security](docs/media/security.svg)

[Home](README.md)  ·  [Guides](docs/README.md)  ·  [Releases](https://github.com/DKSus17/Suspect/releases)

# Security reporting

**[Report a vulnerability privately](https://github.com/DKSus17/Suspect/security/advisories/new)** through GitHub. Keep sensitive details out of public issues, Discord and pull requests.

> [!IMPORTANT]
> If private reporting is unavailable, contact the maintainer through [Patreon](https://www.patreon.com/suspectproject) to arrange a private channel. Send only a short, non-sensitive description until a channel is agreed. Keep security details out of regular Issues.

Include the affected release, platform, observed impact and any safe reproduction steps. Remove credentials, account names and personal paths. Do not send game files, saves or memory dumps.

## Release files

The v2.0.1 executables do not carry a Windows code signature. The launcher checks the signature on the stable update list and verifies the hashes of downloaded components. [Compare your download](docs/INSTALLATION.md#choose-your-download) with the SHA-256 list for the same release. A checksum match confirms that the bytes match the listed file. It does not identify the publisher.
