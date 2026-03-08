#!/usr/bin/env bash

# Set whichever network you would like to test with
# trezoa config set -ul

program_id="TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"

echo "Setup keypairs"
trezoa-keygen new -o confidential-mint.json --no-bip39-passphrase
trezoa-keygen new -o confidential-source.json --no-bip39-passphrase
trezoa-keygen new -o confidential-destination.json --no-bip39-passphrase
mint_pubkey=$(trezoa-keygen pubkey "confidential-mint.json")
source_pubkey=$(trezoa-keygen pubkey "confidential-source.json")
destination_pubkey=$(trezoa-keygen pubkey "confidential-destination.json")

set -ex
echo "Initializing mint"
tpl-token --program-id "$program_id" create-token confidential-mint.json --enable-confidential-transfers auto
echo "Displaying"
tpl-token display "$mint_pubkey"
read  -n 1 -p "..."

echo "Setting up transfer accounts"
tpl-token create-account "$mint_pubkey" confidential-source.json
tpl-token configure-confidential-transfer-account --address "$source_pubkey"
tpl-token create-account "$mint_pubkey" confidential-destination.json
tpl-token configure-confidential-transfer-account --address "$destination_pubkey"
tpl-token mint "$mint_pubkey" 100 confidential-source.json

echo "Displaying"
tpl-token display "$source_pubkey"
read  -n 1 -p "..."

echo "Depositing into confidential"
tpl-token deposit-confidential-tokens "$mint_pubkey" 100 --address "$source_pubkey"
echo "Displaying"
tpl-token display "$source_pubkey"
read  -n 1 -p "..."

echo "Applying pending balances"
tpl-token apply-pending-balance --address "$source_pubkey"
echo "Displaying"
tpl-token display "$source_pubkey"
read  -n 1 -p "..."

echo "Transferring 10"
tpl-token transfer "$mint_pubkey" 10 "$destination_pubkey" --from "$source_pubkey" --confidential
echo "Displaying source"
tpl-token display "$source_pubkey"
echo "Displaying destination"
tpl-token display "$destination_pubkey"
read  -n 1 -p "..."

echo "Applying balance on destination"
tpl-token apply-pending-balance --address "$destination_pubkey"
echo "Displaying destination"
tpl-token display "$destination_pubkey"
read  -n 1 -p "..."

echo "Transferring 0"
tpl-token transfer "$mint_pubkey" 0 "$destination_pubkey" --from "$source_pubkey" --confidential
echo "Displaying destination"
tpl-token display "$destination_pubkey"
read  -n 1 -p "..."

echo "Transferring 0 again"
tpl-token transfer "$mint_pubkey" 0 "$destination_pubkey" --from "$source_pubkey" --confidential
echo "Displaying destination"
tpl-token display "$destination_pubkey"
read  -n 1 -p "..."

echo "Withdrawing 10 from destination"
tpl-token apply-pending-balance --address "$destination_pubkey"
tpl-token withdraw-confidential-tokens "$mint_pubkey" 10 --address "$destination_pubkey"
echo "Displaying destination"
tpl-token display "$destination_pubkey"
read  -n 1 -p "..."
