#!/usr/bin/env bash

iface=$(nmcli -t -f DEVICE connection show --active 2>/dev/null | head -1)
type=$(nmcli -t -f GENERAL.TYPE device show "$iface" 2>/dev/null | cut -d: -f2)
ssid=$(nmcli -t -f NAME connection show --active 2>/dev/null | head -1)
signal=$(nmcli -t -f IN-USE,SIGNAL device wifi 2>/dev/null | grep '^\*' | cut -d: -f2)
ip=$(nmcli -t -f IP4.ADDRESS device show "$iface" 2>/dev/null | cut -d: -f2 | cut -d/ -f1)

jq -n \
    --arg type "$type" \
    --arg iface "$iface" \
    --arg ssid "$ssid" \
    --arg ip "$ip" \
    --argjson signal "${signal:-0}" \
    '{type: $type, iface: $iface, ssid: $ssid, ip: $ip, signal: $signal}'
