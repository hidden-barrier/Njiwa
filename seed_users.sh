#!/usr/bin/env bash
set -uo pipefail

API=http://127.0.0.1:2000
PASS='test-pass-123'   # dummy password, only for local testing

signup() { # username first last phone email
  curl -s -o /dev/null -w "signup $5 -> %{http_code}\n" -X POST "$API/signup" \
    -H 'content-type: application/json' \
    -d "{\"username\":\"$1\",\"firstname\":\"$2\",\"lastname\":\"$3\",\"phone\":\"$4\",\"email\":\"$5\",\"password\":\"$PASS\"}"
}

login() { # email
  curl -s -X POST "$API/login" -H 'content-type: application/json' \
    -d "{\"email\":\"$1\",\"password\":\"$PASS\"}" | jq -r .token
}

mkprod() { # token name description price
  curl -s -o /dev/null -w "product $2 -> %{http_code}\n" -X POST "$API/products" \
    -H "Authorization: Bearer $1" -H 'content-type: application/json' \
    -d "{\"name\":\"$2\",\"description\":\"$3\",\"price\":$4}"
}

signup seller_one Sam Banda 0999000001 seller1@test.com
signup seller_two Tadala Phiri 0888000002 seller2@test.com
signup buyer_one Chikondi Mwale 0999000003 buyer1@test.com

SELLER1=$(login seller1@test.com)
SELLER2=$(login seller2@test.com)
BUYER=$(login buyer1@test.com)

mkprod "$SELLER1" "Used smartphone" "Tecno, good condition" 85000
mkprod "$SELLER2" "Handmade basket" "Woven reed basket" 7000

cat > /tmp/tokens.env <<EOF
export SELLER1=$SELLER1
export SELLER2=$SELLER2
export BUYER=$BUYER
EOF
echo "done. now run:  source /tmp/tokens.env"