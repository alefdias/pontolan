# User Manual — PontoLAN

**PontoLAN** is a messaging and file transfer app for a local area network (LAN), **with no accounts, no passwords and no central server**. Machines talk directly to each other over port **47800/TCP**.

---

## 1. Installation

### Windows (primary)
1. Run the **PontoLAN** installer (`.exe`).
2. Follow the on-screen steps. The installer copies the app to `Program Files\PontoLAN`, creates Start Menu and Desktop shortcuts and automatically opens port **47800/TCP** in Windows Firewall.
3. On the last screen, check the option to start **PontoLAN**.

### Linux (note)
On Linux (such as Fedora, Ubuntu or Debian), the app can be run from the compiled Linux binary or a local package, but **you must manually open port 47800/TCP** in the firewall (see section 7).

---

## 2. First run: set the machine name

The first time you open PontoLAN:
1. You will be asked for a **name for this machine** (for example: `farmacia`, `manutencao` or `cozinha`).
2. This name identifies the computer on the local network and appears to your colleagues.
3. Choose a short, easy-to-type, unambiguous name.

---

## 3. IP Address Book

On wired networks with fixed IPs, you can register the team's computers in the **IP Address Book** to connect quickly by name.

Real configuration example:

| Machine name | IP address |
| --- | --- |
| `farmacia` | `192.168.1.66` |
| `manutencao` | `192.168.1.68` |
| `cozinha` | `192.168.1.70` |

**How to register:**
1. Open the **IP Address Book** in the sidebar.
2. Click **Add contact / machine**.
3. Enter the **name** (e.g. `farmacia`) and the **IP** (e.g. `192.168.1.66`).
4. Save. From then on, PontoLAN shows the machine's status in the list.

---

## 4. Connect by typing the computer name

1. In the search bar or the **Connect** field, type the name of a registered machine (e.g. `cozinha`).
2. Select the result in the list to open the conversation.
3. Type your message and press **Enter** to send.

> **Tip:** You can also click directly on a machine that is already in the IP Address Book list.

---

## 5. Sending files

You can send documents, images, spreadsheets and other files directly over the local network:

- **Drag and drop:** drag the file from File Explorer (or file manager) and drop it inside the conversation window.
- **Attachment button:** click the paperclip/attachment icon next to the message box, choose the file and confirm sending.

The recipient receives the file directly from your machine, without going through the internet.

---

## 6. Voice and video calls

You can make voice or video calls directly over the local network (1-to-1):

1. Open the conversation with the machine that is **online**.
2. Click the **phone** (voice) or **camera** (video) button at the top of the conversation.
3. The other side receives a notification and clicks **Answer** or **Decline**.
4. During the call, use the **Mute**, **Turn off camera** and **End** controls.

> **Note:** On the first call, allow microphone and camera access when Windows prompts you. See more details in [CHAMADAS.md](CHAMADAS.md).

---

## 7. Firewall (port 47800/TCP)

For other machines to send you messages and files, port **47800/TCP** must be open for incoming connections.

### Windows
The installer already creates this rule automatically. If you need to create it manually (in **Command Prompt** or **PowerShell** as Administrator):

```bat
netsh advfirewall firewall add rule name="PontoLAN" dir=in action=allow protocol=TCP localport=47800
```

### Fedora (Linux)
Run in the terminal:

```bash
sudo firewall-cmd --permanent --add-port=47800/tcp
sudo firewall-cmd --reload
```

---

## 8. Messages while the machine is off (outbox queue)

If you send a message while the destination computer is off or off the network:
- The message is not lost: it enters the local **outbox queue** (marked as pending/queued).
- As soon as the other machine comes back online, PontoLAN delivers the pending messages automatically in the order they were sent.

---

## 9. What to do when an IP changes

If a computer changes its IP address (for example, from `192.168.1.70` to `192.168.1.75`):
1. Open the **IP Address Book**.
2. Edit the entry for that machine and update it to the new IP.
3. Save the change and wait a few seconds for reconnection.

---

## 10. Fingerprint and security (TOFU)

PontoLAN uses the **TOFU (Trust On First Use)** model:
- On the first connection to a machine, the app records that computer's **fingerprint** (cryptographic fingerprint).
- If the fingerprint changes unexpectedly on a future connection, PontoLAN displays a **security alert**.
- **When does this happen?** It may be because the system was reinstalled, the app data was deleted, or another device took over the same IP. Confirm with your colleague before accepting the new fingerprint.

---

## 11. Frequently asked questions (FAQ)

**Do I need internet to use PontoLAN?**
No. It works 100% on the local network (wired or internal Wi-Fi).

**Do I need to create an account or password?**
No. Just set the machine name on first run.

**Are messages saved if I close the app?**
Yes. Local history is preserved on the computer when the app restarts.

**Why does a machine show as offline even though it is on?**
Check whether PontoLAN is open on it, whether the IP in the Address Book is correct, and whether port `47800/TCP` is open in the firewall.

---

## 12. Current version limitations

- Works **only on the local network** (does not work over the internet).
- **No groups** (only 1-to-1 conversations and calls between machines).
