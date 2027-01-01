# Security and Privacy — PontoLAN

This document explains, in plain language, what **PontoLAN** protects and what precautions are needed day to day.

---

## What is encrypted and what is not

- **In transit (on the network):** all text messages and files travel encrypted between the two machines over port `47800/TCP`. Anyone merely observing the network cable cannot read the content.
- **On disk (on the computer):** the conversation history saved locally is readable to anyone with access to that machine's user account.

---

## What Fingerprint and TOFU are

- **Fingerprint** is each machine's unique cryptographic "fingerprint".
- **TOFU (Trust On First Use)** means that the first time you talk to a computer, PontoLAN stores its fingerprint.
- If the fingerprint ever changes, the app displays a **security alert**. This can happen if Windows was formatted, the app was reinstalled from scratch, or another device took over the same IP. **Confirm with your colleague** before accepting the new key.

---

## Why there is no account or password

- PontoLAN was built to work **without a central server** on a local network.
- Each machine identifies itself by its configured name and its local key.
- **Implication:** anyone sitting in front of the unlocked computer can use the app on that station. Use a screen lock password in Windows.

---

## Protection limits and recommendations

- The app does **not** protect against a computer already infected with viruses/malware or against a hostile network with active intruders.
- **Recommendations:**
  - Use it on a **trusted wired network** (Private/Domain profile in Windows).
  - Keep **Windows updated** and antivirus active.

---

## Note on LGPD

All data (messages, received files and the IP address book) is stored **only on the local network's own machines**, with no upload to the cloud or external servers.
