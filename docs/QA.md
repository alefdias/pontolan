# Test Checklist (QA) — PontoLAN

Manual script for validation on **3 machines** on the same wired local network (port `47800/TCP`):

| Machine | Configured name | Fixed IP |
| --- | --- | --- |
| Machine A | `farmacia` | `192.168.1.66` |
| Machine B | `manutencao` | `192.168.1.68` |
| Machine C | `cozinha` | `192.168.1.70` |

---

## Prerequisites
- [ ] PontoLAN installed and open on all 3 machines.
- [ ] Firewall rule allowing `47800/TCP` active on all 3 machines.
- [ ] IP Address Book filled in on each machine with the other two peers.

---

## Test Cases

### 1. Network discovery
- [ ] Open the app on `farmacia`, `manutencao` and `cozinha`.
- [ ] **Expected:** Each machine shows the other two as online in the list/address book after a few seconds.

### 2. Connect by name
- [ ] On `farmacia`, type `cozinha` in the search/connect field and select it.
- [ ] **Expected:** The conversation with `cozinha` (`192.168.1.70`) opens without asking for an IP manually.

### 3. Text messages both ways
- [ ] Send a message from `farmacia` to `manutencao`.
- [ ] Reply from `manutencao` to `farmacia`.
- [ ] **Expected:** Both messages appear immediately on both sides, with correct time and order.

### 4. File sending (small and large)
- [ ] Send a small file (e.g. `.txt` or `.png` < 1 MB) from `farmacia` to `cozinha` using drag and drop.
- [ ] Send a large file (e.g. `.zip` or `.pdf` > 50 MB) from `cozinha` to `farmacia` using the attachment button.
- [ ] **Expected:** Progress shown correctly, files received intact (same size/content).

### 5. Offline machine → queue → delivery on reconnect
- [ ] Close PontoLAN (or disconnect the network) on `cozinha`.
- [ ] On `farmacia`, send 3 text messages to `cozinha`.
- [ ] **Expected (offline):** All 3 messages are marked in the outbox queue.
- [ ] Reopen PontoLAN (or reconnect the network) on `cozinha`.
- [ ] **Expected (online):** All 3 messages are delivered automatically in order and the status updates to sent/delivered.

### 6. App restart with history preserved
- [ ] Fully close PontoLAN on `farmacia` and `manutencao`.
- [ ] Reopen the app on both machines.
- [ ] **Expected:** All previous message history and the IP Address Book are still saved.

### 7. Wrong IP in the address book
- [ ] On `farmacia`, temporarily change `cozinha`'s IP to a nonexistent IP (e.g. `192.168.1.250`).
- [ ] Try to send a message.
- [ ] **Expected:** The machine shows as offline/unreachable and the message goes to the queue (without freezing the app). After fixing it to `192.168.1.70`, connection and delivery return to normal.

### 8. Firewall closed
- [ ] Temporarily block port `47800/TCP` on `manutencao`.
- [ ] Try to send a message from `farmacia` to `manutencao`.
- [ ] **Expected:** Connection failure handled with clear feedback (no crash), message queued until the port is open again.

### 9. Fingerprint changed (TOFU security alert)
- [ ] Clear/reset the cryptographic identity on `cozinha` (or simulate another host on the same IP `192.168.1.70`).
- [ ] On `farmacia`, try to communicate with `cozinha`.
- [ ] **Expected:** PontoLAN displays a **security alert** stating that the machine's fingerprint changed, blocking automatic sending until explicit user confirmation.
