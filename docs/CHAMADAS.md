# Voice and Video Calls — PontoLAN

**PontoLAN** lets you make **voice and video** calls directly between two computers on the same local area network (LAN).

---

## How it works
- The two machines talk **directly to each other** via WebRTC P2P (`iceServers: []`).
- Audio and video **do not pass through any server** and **are not recorded**.

## What you need
- Both machines must be on the **same local network** (same router or switch).
- **PontoLAN** must be open on both sides.
- The contact must be **online**.

---

## Real limits
- **Does not work over the internet** or between different networks (there is no relay server).
- Networks with **client isolation** (e.g. hotel Wi-Fi or guest network) block the call.
- **VPNs** and **separate VLANs** usually prevent a direct connection.
- On the first call, you must **allow microphone and camera use** in the Windows prompt.
- Call quality depends only on the **local network** (cable or internal Wi-Fi), not on the internet.
- **There is no group call** in this version (only 1-to-1).

---

## Privacy
- All media (audio and video) is end-to-end encrypted by WebRTC itself (**DTLS-SRTP**) between the two machines.
- **Nothing is saved to disk.**

---

## If there is no audio (Quick checklist)
- [ ] **Windows permission:** is microphone access allowed for apps in Windows?
- [ ] **Mute:** is the **Mute** button enabled in the call window?
- [ ] **Default device:** are the correct microphone and speaker selected as default in Windows?
- [ ] **Firewall:** is the **PontoLAN** rule active for private/domain networks?
- [ ] **Same subnet:** are both machines really on the same local network (no VPN)?
