
# Solana SPL Token Staking Program

A decentralized token staking program built using Solana, Rust, and Anchor Framework.

Users can stake SPL tokens, earn rewards, unstake tokens, and claim accumulated rewards.

## Tech Stack

- Rust
- Solana
- Anchor Framework
- Anchor SPL
- LiteSVM
- NextJs & TypeScript

## Features

- Initialize staking pool
- Initialize staking and reward vaults
- Initialize user staking account
- Stake SPL tokens
- Unstake SPL tokens
- Fund reward vault
- Claim staking rewards
- PDA-based account management
- Reward-per-token accounting

## Project Structure

```text
programs/tkn_staking/src/
├── instructions/
├── states/
├── constants.rs
├── errors.rs
├── rewards.rs
└── lib.rs

tests/
└── lite_svm/
    ├── helpers/
    ├── test_initialize_pool.rs
    ├── test_initialize_vaults.rs
    ├── test_initialize_user_stake.rs
    ├── test_stake.rs
    ├── test_unstake.rs
    ├── test_claim_reward.rs
    └── test_fund_rewards.rs
```

# Installation
### Prerequisites

install:
- Rust
- Solana CLI / Agave CLI
- Anchor CLI
- Node.js
- Yarn or npm

## Clone the repository

```bash
git clone YOUR_GITHUB_REPOSITORY_URL

cd my-token-staking
```
Install dependencies

```bash
yarn install
```

Build the Solana program

```bash
anchor build
```

Testing
Run the LiteSVM integration tests:

```bash
cargo test --test lite_svm
```

Run tests with detailed output:

```bash
cargo test --test lite_svm -- --nocapture
```

## Program Instructions

<table>
  <tr>
    <th width="300">Instruction</th>
    <th width="300">Description</th>
  </tr>
  <tr>
    <td>initialize_pool</td>
    <td>Creates a staking pool.</td>
  </tr>
  <tr>
    <td>initialize_vaults</td>
    <td>Initializes token vaults</td>
  </tr>
   <tr>
    <td>initialize_user_stake</td>
    <td>Creates a user's staking account</td>
  </tr>
   <tr>
    <td>stake</td>
    <td>Deposits staking tokens.</td>
  </tr>
   <tr>
    <td>unstake</td>
    <td>Withdraws staked tokens</td>
  </tr>
   <tr>
    <td>fund_rewards</td>
    <td>Funds the reward vault</td>
  </tr>
    <tr>
    <td>claim_reward</td>
    <td>Claims accumulated rewards</td>
  </tr>
</table>

## Security Considerations

- PDA-based account validation.
- Authority checks for sensitive operations.
- Token mint and ownership validation.
- Checked arithmetic for reward calculations.
- Reward budget limits.
- Validation against zero-value staking and claiming operations.

This project is intended for educational and development purposes. It has not been independently audited and should not be used to custody production funds.

## Future Improvements
- Frontend staking dashboard.
- Transaction history and analytics.
- Multi-pool staking support.
- Advanced reward scheduling.
- Additional security and fuzz testing.


## Author
Pappu Kumar Mandal 

Solana | Rust | Anchor | Web3 Development

<a href= "https://github.com/MandalPappu">GitHub</a> · <a href= "https://x.com/PappuKumar85209">Tweeter</a>



