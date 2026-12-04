#!/usr/bin/env bash
set -euo pipefail

API=http://127.0.0.1:2000
read -rp "Admin email: " ADMIN_EMAIL
read -rsp "Admin password: " ADMIN_PASSWORD; echo

TOKEN=$(curl -s -X POST "$API/login" -H 'content-type: application/json' \
  -d "{\"email\":\"$ADMIN_EMAIL\",\"password\":\"$ADMIN_PASSWORD\"}" | jq -r .token)
[ "$TOKEN" != "null" ] && [ -n "$TOKEN" ] || { echo "login failed"; exit 1; }

# name|description|price (MWK)
products=(
  "Cooking oil 2L|Refined sunflower oil|14500"
  "Rice 5kg|Long grain white rice|18000"
  "Sugar 2kg|White granulated sugar|6500"
  "Salt 1kg|Iodised table salt|1200"
  "Tea bags 100s|Black tea, 100 bags|4800"
  "Bar soap 3 pack|Laundry soap bars|3500"
  "Solar lamp|Rechargeable LED lamp with phone charging|22000"
  "Phone charger|Fast USB-C charger and cable|9500"
  "Bluetooth speaker|Portable speaker, 8 hour battery|35000"
  "School bag|Water-resistant backpack|16000"
  "Mosquito net|Treated net, double bed|11000"
)

for row in "${products[@]}"; do
  IFS='|' read -r name desc price <<< "$row"

  id=$(curl -s -X POST "$API/products" \
    -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
    -d "{\"name\":\"$name\",\"description\":\"$desc\",\"price\":$price}" | jq -r .id)

  seed=$(echo "$name" | tr -c 'a-zA-Z0-9' '-')
  curl -sL "https://picsum.photos/seed/$seed/600/600" -o /tmp/seed.jpg

  curl -s -o /dev/null \
    -w "$name -> product $id, image upload %{http_code}\n" \
    -X POST "$API/products/$id/images" \
    -H "Authorization: Bearer $TOKEN" \
    -F "image=@/tmp/seed.jpg;type=image/jpeg"
done