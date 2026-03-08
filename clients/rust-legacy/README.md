## TPL Token Client

All of the end-to-end tests for tpl-token-2022 exist in this package.

### Requirements

These tests require other built on-chain programs, including:

* tpl-instruction-padding
* tpl-transfer-hook-example
* tpl-transfer-hook-example-downgrade
* tpl-transfer-hook-example-fail
* tpl-transfer-hook-example-success
* tpl-transfer-hook-example-swap
* tpl-transfer-hook-example-swap-with-fee

Built versions of these programs exist in `tests/fixtures`, and may be
regenerated from the following places in this repo:

* clients/rust-legacy/transfer-hook-test-programs/downgrade
* clients/rust-legacy/transfer-hook-test-programs/fail
* clients/rust-legacy/transfer-hook-test-programs/success
* clients/rust-legacy/transfer-hook-test-programs/swap
* clients/rust-legacy/transfer-hook-test-programs/swap-with-fee

Outside of this repo, other built programs are required:

* tpl-instruction-padding
* tpl-transfer-hook-example
