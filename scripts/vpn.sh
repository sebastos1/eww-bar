#!/usr/bin/env bash

# twemoji convert
country_to_flag() {
    local cc=$(echo "$1" | tr '[:lower:]' '[:upper:]')
    local offset=127397
    printf "\U$(printf %x $((offset + $(printf '%d' "'${cc:0:1}"))))"
    printf "\U$(printf %x $((offset + $(printf '%d' "'${cc:1:1}"))))"
}

status=$(mullvad status)

if echo "$status" | grep -q "Connected"; then

    # get country from relay line (us-sjc-wg-504)
    country=$(echo "$status" | grep "Relay:" | awk '{print $2}' | cut -d'-' -f1)

    # get city from visible location:
    city=$(echo "$status" | grep "Visible location:" | sed -n 's/.*,\s*\([^.]*\)\..*/\1/p')

    flag=$(country_to_flag "$country")

    jq -n \
        --arg connected "true" \
        --arg flag "$flag" \
        --arg city "$city" \
        --arg country "$country" \
        '{connected: true, flag: $flag, city: $city, country: $country}'
else
    echo '{"connected": false, "flag": "", "city": "", "country": ""}'
fi
