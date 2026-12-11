#!/usr/bin/env bash
set -euo pipefail

STATE_DIR="/tmp/nmrs-tui-virtual-wifi"
PID_FILE="$STATE_DIR/pids"
CLIENT_FILE="$STATE_DIR/client_if"
AP_NS="nmrs-virtual-ap"

require_root() {
    if [[ $EUID -ne 0 ]]; then
        echo "Error: run with sudo ($0 ${1:-run})" >&2
        exit 1
    fi
}

list_hwsim_ifaces() {
    local net driver
    for net in /sys/class/net/*; do
        [[ -e "$net/device/driver" ]] || continue
        driver=$(basename "$(readlink -f "$net/device/driver")")
        if [[ "$driver" == "mac80211_hwsim" ]]; then
            basename "$net"
        fi
    done | sort -V
}

move_phy_to_netns() {
    local iface="$1"
    local ns="$2"
    local phy_idx
    phy_idx=$(cat "/sys/class/net/${iface}/phy80211/index")

    if command -v iw >/dev/null 2>&1; then
        iw phy "phy${phy_idx}" set netns name "$ns"
        return
    fi

    # Pure-stdlib nl80211 NL80211_CMD_SET_WIPHY_NETNS fallback (no `iw` needed)
    python3 - "$phy_idx" "/var/run/netns/${ns}" <<'PY'
import os, socket, struct, sys

phy_idx = int(sys.argv[1])
ns_path = sys.argv[2]

NETLINK_GENERIC = 16
NLM_F_REQUEST = 1
NLM_F_ACK = 4
NLMSG_ERROR = 2
GENL_ID_CTRL = 16
CTRL_CMD_GETFAMILY = 3
CTRL_ATTR_FAMILY_ID = 1
CTRL_ATTR_FAMILY_NAME = 2
NL80211_CMD_SET_WIPHY_NETNS = 49
NL80211_ATTR_WIPHY = 1
NL80211_ATTR_NETNS_FD = 219

def nla(attr_type: int, payload: bytes) -> bytes:
    nla_len = 4 + len(payload)
    pad = (4 - (nla_len % 4)) % 4
    return struct.pack("HH", nla_len, attr_type) + payload + b"\x00" * pad

def nlmsg(msg_type: int, flags: int, seq: int, body: bytes) -> bytes:
    return struct.pack("IHHII", 16 + len(body), msg_type, flags, seq, 0) + body

def parse_attrs(buf: bytes) -> dict[int, bytes]:
    attrs = {}
    off = 0
    while off + 4 <= len(buf):
        nla_len, nla_type = struct.unpack_from("HH", buf, off)
        if nla_len < 4:
            break
        attrs[nla_type & 0x3FFF] = buf[off + 4 : off + nla_len]
        off += (nla_len + 3) & ~3
    return attrs

sock = socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, NETLINK_GENERIC)
sock.bind((0, 0))

# 1. Resolve nl80211 family ID
body = struct.pack("BBH", CTRL_CMD_GETFAMILY, 1, 0) + nla(CTRL_ATTR_FAMILY_NAME, b"nl80211\x00")
sock.send(nlmsg(GENL_ID_CTRL, NLM_F_REQUEST, 1, body))
resp = sock.recv(4096)
_, rtype, _, _, _ = struct.unpack_from("IHHII", resp, 0)
if rtype == NLMSG_ERROR:
    err = struct.unpack_from("i", resp, 16)[0]
    raise OSError(-err, os.strerror(-err))
fam_id = struct.unpack("H", parse_attrs(resp[20:])[CTRL_ATTR_FAMILY_ID])[0]

# 2. Move wiphy into target netns
ns_fd = os.open(ns_path, os.O_RDONLY)
try:
    body = (
        struct.pack("BBH", NL80211_CMD_SET_WIPHY_NETNS, 1, 0)
        + nla(NL80211_ATTR_WIPHY, struct.pack("I", phy_idx))
        + nla(NL80211_ATTR_NETNS_FD, struct.pack("I", ns_fd))
    )
    sock.send(nlmsg(fam_id, NLM_F_REQUEST | NLM_F_ACK, 2, body))
    resp = sock.recv(4096)
    _, rtype, _, _, _ = struct.unpack_from("IHHII", resp, 0)
    if rtype == NLMSG_ERROR:
        err = struct.unpack_from("i", resp, 16)[0]
        if err != 0:
            raise OSError(-err, os.strerror(-err))
finally:
    os.close(ns_fd)
    sock.close()
PY
}

stop_virtual() {
    require_root stop

    # Release client virtual radio(s) from NetworkManager/wpa_supplicant first
    local iface
    while read -r iface; do
        [[ -n "$iface" ]] || continue
        nmcli dev disconnect "$iface" >/dev/null 2>&1 || true
        nmcli dev set "$iface" managed no >/dev/null 2>&1 || true
        ip link set "$iface" down 2>/dev/null || true
    done < <(list_hwsim_ifaces)

    if [[ -f "$PID_FILE" ]]; then
        while read -r pid; do
            [[ -n "$pid" ]] && kill "$pid" 2>/dev/null || true
        done < "$PID_FILE"
        sleep 0.4
        while read -r pid; do
            [[ -n "$pid" ]] && kill -9 "$pid" 2>/dev/null || true
        done < "$PID_FILE"
    fi

    # Catch any stray daemons referencing STATE_DIR or inside AP_NS
    pkill -f "$STATE_DIR" 2>/dev/null || true
    if ip netns list 2>/dev/null | grep -qw "$AP_NS"; then
        local nspid
        while read -r nspid; do
            [[ -n "$nspid" ]] && kill -9 "$nspid" 2>/dev/null || true
        done < <(ip netns pids "$AP_NS" 2>/dev/null || true)
        ip netns del "$AP_NS" 2>/dev/null || true
    fi

    # Remove temporary Test-* NM connection profiles created during testing
    local conn
    while read -r conn; do
        [[ -n "$conn" ]] && nmcli con delete "$conn" >/dev/null 2>&1 || true
    done < <(nmcli -t -f NAME con show 2>/dev/null | grep '^Test-' || true)

    if [[ -d /sys/module/mac80211_hwsim ]]; then
        local unloaded=0
        for _ in $(seq 1 15); do
            if rmmod mac80211_hwsim 2>/dev/null; then
                unloaded=1
                break
            fi
            sleep 0.25
        done
        if [[ "$unloaded" -eq 0 ]]; then
            echo "[virtual-wifi] Warning: mac80211_hwsim is still busy; retry: sudo rmmod mac80211_hwsim" >&2
        fi
    fi

    rm -rf "$STATE_DIR"
    echo "[virtual-wifi] Stopped and cleaned up."
}

generate_eap_certs() {
    openssl req -x509 -newkey rsa:2048 -nodes \
        -keyout "$STATE_DIR/ca.key" \
        -out "$STATE_DIR/ca.pem" \
        -days 30 \
        -subj "/CN=Test-Enterprise-CA" >/dev/null 2>&1

    openssl req -newkey rsa:2048 -nodes \
        -keyout "$STATE_DIR/server.key" \
        -out "$STATE_DIR/server.csr" \
        -subj "/CN=radius.test.local" >/dev/null 2>&1

    openssl x509 -req \
        -in "$STATE_DIR/server.csr" \
        -CA "$STATE_DIR/ca.pem" \
        -CAkey "$STATE_DIR/ca.key" \
        -CAcreateserial \
        -out "$STATE_DIR/server.pem" \
        -days 30 >/dev/null 2>&1

    chmod 644 "$STATE_DIR/ca.pem"

    cat > "$STATE_DIR/hostapd.eap_user" <<'EOF'
# Phase 1 outer identity (supports PEAP and TTLS)
*	PEAP,TTLS
# Phase 2 inner auth (PEAP/MSCHAPv2 and TTLS/PAP+MSCHAPv2)
"student"	MSCHAPV2,TTLS-PAP,TTLS-MSCHAPV2	"password123"	[2]
EOF
}

start_captive_portal_server() {
    local bind_ip="$1"
    cat > "$STATE_DIR/portal.py" <<'PY'
import http.server
import socketserver
import sys

BIND_IP = sys.argv[1]
PORT = 80

LOGIN_HTML = b"""<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>University Wi-Fi Login</title></head>
<body style="font-family:sans-serif;max-width:420px;margin:60px auto;text-align:center;">
  <h1>University Guest Portal</h1>
  <p>Sign in with your university ID to access the network.</p>
  <form method="POST" action="/login">
    <input name="user" placeholder="Student ID" style="display:block;width:100%;padding:8px;margin:8px 0;"><br>
    <input name="pass" type="password" placeholder="Password" style="display:block;width:100%;padding:8px;margin:8px 0;"><br>
    <button type="submit" style="padding:10px 24px;">Log In</button>
  </form>
</body>
</html>
"""

class PortalHandler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/login":
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(LOGIN_HTML)))
            self.end_headers()
            self.wfile.write(LOGIN_HTML)
        else:
            # Redirect all connectivity checks (/generate_204, /check_network_status.txt, etc.)
            self.send_response(302)
            self.send_header("Location", f"http://{BIND_IP}/login")
            self.end_headers()

    def do_POST(self):
        body = b"<h1>Connected to University Wi-Fi!</h1>"
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format, *args):
        pass

socketserver.TCPServer.allow_reuse_address = True
with socketserver.TCPServer((BIND_IP, PORT), PortalHandler) as httpd:
    httpd.serve_forever()
PY

    ip netns exec "$AP_NS" python3 "$STATE_DIR/portal.py" "$bind_ip" > "$STATE_DIR/portal.log" 2>&1 &
    echo $! >> "$PID_FILE"
}

start_ap() {
    local idx="$1"
    local iface="$2"
    local ssid="$3"
    local channel="$4"
    local extra_cfg="$5"
    local portal="${6:-0}"
    local ip_addr="10.99.${idx}.1"
    local dhcp_start="10.99.${idx}.10"
    local dhcp_end="10.99.${idx}.50"

    ip netns exec "$AP_NS" ip link set "$iface" up
    ip netns exec "$AP_NS" ip addr flush dev "$iface"
    ip netns exec "$AP_NS" ip addr add "${ip_addr}/24" dev "$iface"

    local conf="$STATE_DIR/hostapd-${idx}.conf"
    local log="$STATE_DIR/hostapd-${idx}.log"
    cat > "$conf" <<EOF
interface=${iface}
driver=nl80211
ssid=${ssid}
hw_mode=g
channel=${channel}
country_code=US
wmm_enabled=1
${extra_cfg}
EOF

    if ! ip netns exec "$AP_NS" hostapd -B -P "$STATE_DIR/hostapd-${idx}.pid" -f "$log" "$conf"; then
        echo "[virtual-wifi] hostapd failed for ${ssid} (${iface}):" >&2
        cat "$log" >&2 || true
        return 1
    fi
    cat "$STATE_DIR/hostapd-${idx}.pid" >> "$PID_FILE"

    if [[ "$portal" == "1" ]]; then
        ip netns exec "$AP_NS" dnsmasq \
            --no-resolv \
            --interface="$iface" \
            --listen-address="$ip_addr" \
            --bind-interfaces \
            --except-interface=lo \
            --dhcp-range="${dhcp_start},${dhcp_end},12h" \
            --dhcp-option="option:router,${ip_addr}" \
            --dhcp-option="option:dns-server,${ip_addr}" \
            --dhcp-option="114,http://${ip_addr}/login" \
            --address="/#/${ip_addr}" \
            --pid-file="$STATE_DIR/dnsmasq-${idx}.pid" \
            --dhcp-leasefile="$STATE_DIR/dnsmasq-${idx}.leases" \
            --log-facility="$STATE_DIR/dnsmasq-${idx}.log"
        start_captive_portal_server "$ip_addr"
    else
        ip netns exec "$AP_NS" dnsmasq \
            --port=0 \
            --interface="$iface" \
            --listen-address="$ip_addr" \
            --bind-interfaces \
            --except-interface=lo \
            --dhcp-range="${dhcp_start},${dhcp_end},12h" \
            --dhcp-option="option:router,${ip_addr}" \
            --pid-file="$STATE_DIR/dnsmasq-${idx}.pid" \
            --dhcp-leasefile="$STATE_DIR/dnsmasq-${idx}.leases" \
            --log-facility="$STATE_DIR/dnsmasq-${idx}.log"
    fi
    cat "$STATE_DIR/dnsmasq-${idx}.pid" >> "$PID_FILE"
}

start_virtual() {
    require_root start

    # Clean up any leftover radios/daemons/netns before starting
    if [[ -d /sys/module/mac80211_hwsim ]] || [[ -d "$STATE_DIR" ]] || ip netns list 2>/dev/null | grep -qw "$AP_NS"; then
        stop_virtual
    fi

    # Auto-cleanup if anything fails mid-startup
    trap 'echo "[virtual-wifi] Startup failed, cleaning up..." >&2; stop_virtual' ERR

    mkdir -p "$STATE_DIR"
    : > "$PID_FILE"

    ip netns add "$AP_NS"
    ip netns exec "$AP_NS" ip link set lo up

    modprobe mac80211_hwsim radios=6

    local ifaces=()
    for _ in $(seq 1 30); do
        mapfile -t ifaces < <(list_hwsim_ifaces)
        if [[ ${#ifaces[@]} -ge 6 ]]; then
            break
        fi
        sleep 0.1
    done

    if [[ ${#ifaces[@]} -lt 6 ]]; then
        echo "Error: expected 6 mac80211_hwsim radios, found ${#ifaces[@]}" >&2
        false
    fi

    # Isolate ALL 5 AP radios in AP_NS so the host routes to them over virtual Wi-Fi
    # (and host NetworkManager only sees the single virtual client radio)
    for i in 0 1 2 3 4; do
        nmcli dev set "${ifaces[$i]}" managed no >/dev/null 2>&1 || true
        move_phy_to_netns "${ifaces[$i]}" "$AP_NS"
    done
    sleep 0.3

    local client_if="${ifaces[5]}"
    echo "$client_if" > "$CLIENT_FILE"
    nmcli dev set "$client_if" managed yes >/dev/null 2>&1 || true

    generate_eap_certs

    # 1. Open
    start_ap 1 "${ifaces[0]}" "Test-Open" 1 ""

    # 2. WPA2-PSK
    start_ap 2 "${ifaces[1]}" "Test-WPA2-PSK" 6 "wpa=2
wpa_key_mgmt=WPA-PSK
rsn_pairwise=CCMP
wpa_passphrase=password123"

    # 3. WPA3-SAE
    start_ap 3 "${ifaces[2]}" "Test-WPA3-SAE" 11 "wpa=2
wpa_key_mgmt=SAE
rsn_pairwise=CCMP
ieee80211w=2
sae_pwe=2
wpa_passphrase=password123"

    # 4. WPA2-Enterprise (PEAP/MSCHAPv2 + TTLS/PAP+MSCHAPv2)
    start_ap 4 "${ifaces[3]}" "Test-Enterprise-EAP" 1 "wpa=2
wpa_key_mgmt=WPA-EAP
rsn_pairwise=CCMP
ieee8021x=1
eap_server=1
eap_user_file=${STATE_DIR}/hostapd.eap_user
ca_cert=${STATE_DIR}/ca.pem
server_cert=${STATE_DIR}/server.pem
private_key=${STATE_DIR}/server.key"

    # 5. University Captive Portal (Open + DNS hijack + HTTP 302 login page)
    start_ap 5 "${ifaces[4]}" "Test-Univ-Portal" 6 "" 1

    trap - ERR

    # Trigger an initial scan on the single virtual client interface
    sleep 1
    nmcli dev wifi rescan ifname "$client_if" >/dev/null 2>&1 || true

    cat <<EOF
[virtual-wifi] Ready! Client interface: ${client_if} (your real wlan0 is untouched)
  Test-Open            -> Open (no password)
  Test-WPA2-PSK        -> WPA2-PSK        | pass: password123
  Test-WPA3-SAE        -> WPA3-SAE        | pass: password123
  Test-Enterprise-EAP  -> WPA2-EAP        | user: student | pass: password123 (PEAP/MSCHAPv2 or TTLS/PAP)
                          Test CA cert:   ${STATE_DIR}/ca.pem
  Test-Univ-Portal     -> Captive Portal  | Open Wi-Fi -> http://10.99.5.1/login
EOF
}

case "${1:-run}" in
    start)
        start_virtual
        ;;
    stop)
        stop_virtual
        ;;
    run)
        trap stop_virtual EXIT INT TERM
        start_virtual
        echo "[virtual-wifi] Press Ctrl+C to stop and clean up..."
        while true; do sleep 3600; done
        ;;
    *)
        echo "Usage: sudo $0 [run|start|stop]" >&2
        exit 1
        ;;
esac
