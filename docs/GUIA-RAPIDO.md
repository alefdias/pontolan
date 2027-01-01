# Quick Guide (1 A4 Page) — PontoLAN

1. **Install the `.exe`**
   Run `PontoLAN-Setup-0.2.0.exe`. If Windows shows an unknown publisher warning, click **More info → Run anyway**.
2. **Set the machine name**
   On first launch, type this station's name (e.g. `farmacia`, `manutencao` or `cozinha`).
3. **Fill in the IP Address Book**
   Write down the fixed IPs of the stations below and register them in the **IP Address Book**:

   | Machine name | Fixed IP |
   | --- | --- |
   | _______________________ | `___.___.___.___` |
   | _______________________ | `___.___.___.___` |
   | _______________________ | `___.___.___.___` |

4. **Test the connection**
   In the IP Address Book, click **Test** to confirm that the machine responds on port `47800/TCP`.
5. **Send the first message**
   Select the contact in the sidebar, type the message and press **Enter**.
6. **Test a call (voice/video)**
   With the contact online, click the **phone** or **camera** icon at the top of the conversation (both machines must be on the same local network).

---

## If it does not connect (4-item checklist)
- [ ] **IP:** does the IP address in the Address Book match the other machine's current IP?
- [ ] **Port:** are both machines using port `47800/TCP`?
- [ ] **Firewall:** is the `"PontoLAN"` inbound rule (`47800/TCP`) active in Windows?
- [ ] **App open:** is PontoLAN open on both computers?
