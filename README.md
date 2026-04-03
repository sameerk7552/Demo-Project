# Demo-Project
# 🗳️ OpenVote — Permissionless Voting on Stellar

OpenVote is a fully **permissionless, decentralized voting protocol** built on the Stellar Soroban smart contract platform.

It enables anyone to:

* Create polls
* Vote on polls
* View results

No admins. No approvals. No censorship.

---

## 🚀 Features

* ✅ Fully permissionless (no owner/admin roles)
* 🗳️ Anyone can create polls
* 🧑‍🤝‍🧑 Anyone can vote
* ❌ Double voting prevention
* ⏳ Deadline-based voting
* 📊 On-chain vote counting
* ⚡ Built on Stellar Soroban (fast + low fees)

---

## 🧠 Philosophy

OpenVote is designed around a core Web3 principle:

> If a system requires permission, it is not truly decentralized.

This protocol removes all centralized control:

* No `addCandidate`
* No poll approval
* No role-based restrictions

Every action is open to every user by default.

---

## 🏗️ Smart Contract Overview

### 📦 Data Structures

* **Poll**

  * Question
  * Options
  * Deadline

* **Storage Keys**

  * `Poll(poll_id)`
  * `Vote(poll_id, voter)`
  * `VoteCount(poll_id, option)`
  * `PollCount`

---

## 🔑 Core Functions

### 🗳️ Create Poll

```rust
create_poll(question, options, deadline)
```

* Anyone can create a poll
* Returns a unique `poll_id`

---

### 🧑 Vote

```rust
vote(poll_id, voter, option)
```

* Requires wallet authentication
* Prevents double voting
* Updates vote count

---

### 📊 Get Vote Count

```rust
get_vote_count(poll_id, option)
```

---

### 📄 Get Poll

```rust
get_poll(poll_id)
```

---

### 🔢 Get Poll Count

```rust
get_poll_count()
```

---

## ⚙️ Tech Stack

* **Smart Contract:** Rust + Soroban SDK
* **Blockchain:** Stellar
* **Frontend (optional):** React / Next.js
* **Wallet:** Freighter

---

## 🛠️ Setup & Build

### 1. Install Dependencies

* Rust
* Soroban CLI

```bash
cargo install soroban-cli
```

---

### 2. Build Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

---

### 3. Deploy Contract

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/voting_contract.wasm \
  --source <your-account>
```

---

## 🧪 Example Usage

### Create Poll

* Question: "Best blockchain?"
* Options: ["Ethereum", "Solana", "Stellar"]
* Deadline: Unix timestamp

---

### Vote

* Select poll
* Choose option
* Submit transaction via wallet

---

## 🔒 Security Considerations

* ✔️ Double voting prevented via `(poll_id, voter)`
* ✔️ Option validation enforced
* ✔️ Deadline enforced

---

## ⚠️ Limitations

* No native iteration over all voters (Soroban limitation)
* Poll discovery requires frontend indexing
* Votes are public (not anonymous)

---

## 🔮 Future Improvements

* 🪙 Token-weighted voting
* 🔒 Private voting (ZK proofs)
* 🌐 IPFS metadata support
* 📊 Off-chain indexing (The Graph equivalent)
* 🧾 DAO governance integration

---

## 💡 Naming

Project Name: **OpenVote**

Other ideas:

* StellarPoll
* VoteXLM
* FreeVote
* PollChain

---

id link : CCQWAQBA6W2LK3PXRDYTCUTGTFE3Q27HMYUWOE25EKDVCLMXSCX6P3JH\
 url : https://stellar.expert/explorer/testnet/contract/CCQWAQBA6W2LK3PXRDYTCUTGTFE3Q27HMYUWOE25EKDVCLMXSCX6P3JH


<img width="1903" height="919" alt="Screenshot 2026-04-03 230829" src="https://github.com/user-attachments/assets/3b6a4f69-b6ef-4352-b2a4-63e9affbfe44" />


