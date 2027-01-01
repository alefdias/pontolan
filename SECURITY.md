# Security Policy — PontoLAN

## How to report a vulnerability
If you find a security flaw, **do not open a public issue**.
Contact the maintainer directly through a private channel, describing:
- Steps to reproduce the problem;
- PontoLAN version affected;
- Impact observed.

## Scope
In scope for analysis:
- Communication protocol on port `47800/TCP`;
- Cryptographic handshake and fingerprint verification (TOFU);
- Local storage of messages and contacts;
- File transfer and hash validation.

## Out of scope
- Hostile local network or one compromised by active intruders;
- Machine already infected with malware;
- Outdated Windows operating system or one without basic protection.

## Commitments
- PontoLAN **does not collect telemetry** or send data outside the local network.
- Private keys, `.pfx` certificates and passwords are **never** committed to this repository.
