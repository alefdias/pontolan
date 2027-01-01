# Code Signing — PontoLAN

This guide explains how digital signing of Windows executables works and what options exist for **PontoLAN**.

---

## Why does Windows show "Unknown publisher" (SmartScreen)?

When a `.exe` file has no digital signature issued by a Certificate Authority (CA) recognized by Microsoft, **Windows Defender SmartScreen** displays a "Windows protected your PC" or "Unknown publisher" warning.

- This does **not** indicate a virus or malware.
- It only means the file has no accumulated reputation or associated commercial certificate yet.
- On internal local networks, the user can click **"More info" → "Run anyway"** to proceed.

---

## Certificate Options

1. **OV / EV Code Signing (Commercial Certificate)**
   - Annual purchase from a Certificate Authority (e.g. DigiCert, Sectigo, GlobalSign).
   - Requires a physical USB token or cloud HSM.
   - Reduces (or eliminates, with EV/reputation) SmartScreen warnings.

2. **Azure Trusted Signing**
   - Microsoft's cloud signing service.
   - Requires registration and a verifiable company/organization history.
   - Integrates well with CI/CD pipelines.

3. **No Certificate (internal distribution)**
   - Viable for use on a controlled local network (e.g. `farmacia`, `manutencao`, `cozinha`).
   - Simply instruct installers to accept the initial SmartScreen warning.

---

## Repository Security Rule

- The repository **never** stores `.pfx` files, private keys or passwords.
- In automations (GitHub Actions), the certificate and password must live exclusively in **Secrets** (`WIN_CERT_BASE64` and `WIN_CERT_PASSWORD`).
