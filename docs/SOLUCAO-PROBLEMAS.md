# Troubleshooting — PontoLAN

| Symptom | Likely cause | What to do |
| --- | --- | --- |
| **"Does not connect"** | Wrong IP in the address book, app closed on the other side, or port `47800/TCP` blocked | Check the IP in the Address Book, verify the app is open on the other machine, and check the firewall rule. |
| **"Connects and drops"** | Another simultaneous connection won the race (the app keeps only one connection per machine) | Wait a few seconds; if it persists, close and reopen the app on only one side. |
| **Message stays "pending"** | Recipient offline | Normal: the message sits in the outbox queue and is delivered automatically when the machine comes back. |
| **"Clock out of tolerance"** | More than **10 minutes** difference between the machines' clocks | Fix the date and time in Windows on both machines (or enable automatic sync). |
| **"Fingerprint changed" alert** | The other machine's identity was recreated (formatted or data folder deleted) | Confirm with your colleague through another channel (phone/in person) before accepting the new fingerprint. |
| **File refused / "hash mismatch"** | Transfer corrupted during sending | Ask for the file to be sent again. |
| **Call with no audio** | Microphone blocked in Windows, mute button active, or wrong default device | Allow the microphone in Windows settings, check that **Mute** is not active and check the default device. |
| **Call does not connect** | Machines on different networks, VLAN/VPN, or guest Wi-Fi with client isolation | Connect both machines to the same local network (preferably wired) and disable VPNs. |

---

## How to ask for help

If you need technical support, note down and report:
- **PontoLAN version** (e.g. `0.2.0`)
- **IP** of both machines involved
- **Port** configured (default `47800/TCP`)
- **Fingerprint** shown in Settings
- **Approximate time** when the problem occurred
