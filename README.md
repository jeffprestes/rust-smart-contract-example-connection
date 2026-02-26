# Rust Smart Contract Example Connection

A Rust example project demonstrating how to connect to an Ethereum smart contract using the [Alloy](https://alloy.rs/) library. This project queries the USDC ERC-20 token contract on Ethereum Mainnet to retrieve token metadata and wallet balances.

## Features

- Connect to Ethereum (or any EVM-compatible network) via HTTP RPC
- Define ERC-20 contract ABI using the `sol!` macro (no JSON files needed)
- Query token metadata: name, symbol, decimals, total supply
- Query wallet token balance
- Wallet signing support via private key
- Environment-based configuration using `.env` files

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)
- An Ethereum RPC endpoint (e.g., [Infura](https://infura.io/), [Alchemy](https://www.alchemy.com/), or a local node)
- An Ethereum wallet private key

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `alloy` | 1.7.3 | Ethereum interaction (provider, signer, ABI) |
| `tokio` | 1.49.0 | Async runtime |
| `eyre` | 0.6.12 | Error handling |
| `dotenvy` | 0.15.7 | `.env` file loading |
| `tracing` | 0.1.44 | Structured logging |
| `tracing-subscriber` | 0.3.22 | Log formatting |

## Setup

1. **Clone the repository**

   ```bash
   git clone https://github.com/jeffprestes/rust-smart-contract-example-connection.git
   cd rust-smart-contract-example-connection
   ```

2. **Create a `.env` file** in the project root:

   ```env
   RPC_URL=https://mainnet.infura.io/v3/YOUR_INFURA_PROJECT_ID
   PRIVATE_KEY=your_private_key_here
   ```

   > **Warning:** Never commit your `.env` file or expose your private key. The `.gitignore` already excludes it.

3. **Build the project**

   ```bash
   cargo build
   ```

4. **Run the project**

   ```bash
   cargo run
   ```

## What It Does

The program connects to Ethereum Mainnet and interacts with the **USDC contract** (`0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48`):

1. Loads RPC URL and private key from environment variables
2. Sets up an Ethereum wallet from the private key
3. Creates an HTTP provider with wallet signing support
4. Retrieves and logs:
   - Chain ID of the connected network
   - Wallet address
   - Token name, symbol, decimals, and total supply
   - Wallet's USDC balance

## Example Output

```
INFO Iniciando o exemplo de conexão com contrato inteligente usando Rust e Alloy
INFO Sumario da configuração:
INFO Conectado à rede com Chain ID: 1
INFO Endereço da carteira: 0x...
INFO Endereço do contrato USDC: 0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48
INFO Sumario do token:
INFO Nome do token: USD Coin
INFO Símbolo do token: USDC
INFO Decimais do token: 6
INFO Total supply do token: ...
INFO Saldo da carteira: ...
```

## ERC-20 ABI

The contract interface is defined inline using Alloy's `sol!` macro, covering all standard ERC-20 functions and events:

- `name()`, `symbol()`, `decimals()`, `totalSupply()`
- `balanceOf(address)`
- `transfer(address, uint256)`, `transferFrom(address, address, uint256)`
- `approve(address, uint256)`, `allowance(address, address)`
- `Transfer` and `Approval` events

## License

MIT
