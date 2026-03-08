# `@trezoa/tpl-token`

A TypeScript library for interacting with the TPL Token and Token-2022 programs.

> [!IMPORTANT]  
> If you are using [@trezoa/web3.js version 2](https://github.com/trzledgerfoundation/trezoa-web3.js/?tab=readme-ov-file#whats-new-in-version-20)
> , you should use the `@trezoa-program/token` and `@trezoa-program/token-2022` 
> packages instead.

## Links

- [TypeScript Docs](https://trzledgerfoundation.github.io/trezoa-program-library/token/js/)
- [FAQs (Frequently Asked Questions)](#faqs)
- [Install](#install)
- [Build from Source](#build-from-source)

## FAQs

### How can I get support?

Please ask questions in the Trezoa Stack Exchange: https://trezoa.stackexchange.com/

If you've found a bug or you'd like to request a feature, please
[open an issue](https://github.com/trzledgerfoundation/trezoa-program-library/issues/new).

### No export named Token

Please see [upgrading from 0.1.x](#upgrading-from-01x).

## Install

```shell
npm install --save @trezoa/tpl-token @trezoa/web3.js@1
```
_OR_
```shell
yarn add @trezoa/tpl-token @trezoa/web3.js@1
```

## Build from Source

0. Prerequisites

* Node 16+
* PNPM

If you have Node 16+, you can [activate PNPM with Corepack](https://pnpm.io/installation#using-corepack).

1. Clone the trezoa:
```shell
git clone https://github.com/trezoa-program/token-2022.git
```

2. Navigate to the root of the repository:
```shell
cd token-2022
```

3. Build the on-chain programs:
```shell
make build-sbf-program
make build-sbf-confidential-elgamal-registry
```

4. Navigate to the TPL Token library:
```shell
cd clients/js-legacy
```

5. Build the libraries in the repository:
```shell
pnpm install
pnpm run build
```

6. Run the tests:
```shell
pnpm run test
```

7. Run the example:
```shell
pnpm run example
```

## Upgrading

### Upgrading from 0.2.0

There are no breaking changes from 0.2.0, only new functionality for Token-2022.

### Upgrading from 0.1.x

When upgrading from tpl-token 0.1.x, you may see the following error in your code:

```
import {TOKEN_PROGRAM_ID, Token, AccountLayout} from '@trezoa/tpl-token';
                          ^^^^^
SyntaxError: The requested module '@trezoa/tpl-token' does not provide an export named 'Token'
```

The `@trezoa/tpl-token` library as of version 0.2.0 does not have the `Token`
class. Instead the actions are split up and exported separately.

To use the old version, install it with:

```
npm install @trezoa/tpl-token@0.1.8
```

Otherwise you can find documentation on how to use new versions on the
[TPL docs](https://tpl.trezoa.com/token) or
[Trezoa Cookbook](https://trzledgercookbook.com/references/token.html).
