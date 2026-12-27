# Beacon

A network panel for KDE Plasma 6: which program is using the internet, Wi-Fi, Bluetooth and Tailscale in one window.

[Türkçe](README.tr.md)

- **Programs:** live download and upload per program, daily totals for the last two months. Slow a program down or cut its internet; the rule stays until you remove it.
- **Networks:** connect, share with a QR code, forget, change DNS (Cloudflare, Google, Quad9), hidden networks, VPN profiles. A wrong password doesn't leave a broken saved network behind.
- **Bluetooth:** battery, sound codec, pairing, and a reconnect button for a stuck headset.
- **Tailscale:** who is online, send files by dropping them on a device, exit node, a notification when the connection or a device you watch drops.
- **Why is it slow?** Checks cable or Wi-Fi, router, internet, DNS, sign-in page and heavy programs in order, and says what is wrong.

The interface is in Turkish.

## Install

```bash
sudo pacman -S --needed rust qt6-declarative kirigami networkmanager bluez libnotify nftables
./kur.sh
```

This installs for your user only; `./kaldir.sh` undoes it. Tailscale is optional.

### The counter service

Without it Beacon shows live speeds only, and only for TCP. Daily totals, limits and blocking need a small system service, installed from the Programs page or with `beacon hizmet kur`. Plasma asks for your password once.

It counts bytes per program with nftables, in its own table, and never sees addresses or content. Traffic inside your home network and Tailscale is not counted. Each user sees and limits only their own programs. A limit applies to a program as a whole, using the systemd scope Plasma starts it in; programs started from a terminal count as that terminal.

| Command | |
|---|---|
| `beacon [programlar\|aglar\|bluetooth\|tailscale\|teshis]` | open the window on a page |
| `beacon neden` | run the "why is it slow" check in the terminal |
| `beacon hizmet kur` / `kaldir` | install or remove the counter service |

Ctrl+1 to Ctrl+5 switch pages, F5 refreshes, Esc closes the open row.

## Tests

`testler/hepsi.sh` tests the service with real traffic in an isolated network namespace, the diagnosis against eleven faults, and the interface in an invisible KWin session with a fake NetworkManager, Bluetooth and Tailscale. It never touches your real connections.

## License

GPL-3.0-or-later
