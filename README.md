# codemarket
# CodeMarket – GitHub Source Code NFT Minting on Solana

A professional, production‑ready open‑source project built using **Anchor v0.32.1** and **Solana Web3**. CodeMarket allows developers to **mint their source code (GitHub repository URL)** as an **NFT**, enabling ownership, proof‑of‑work, code licensing, and digital marketplace monetization.

---

## 🚀 Overview

CodeMarket solves a real‑world problem: developers create high‑quality source code (e.g., animated landing pages, UI kits, components, templates) but struggle to **sell, license, or protect their work**.

This project turns any GitHub repository URL into an **NFT with verifiable metadata**. Once minted:

* The NFT proves originality of work.
* Developers can sell their code as digital assets.
* Organizations can verify authorship and authenticity.
* Code stays open‑source but ownership remains traceable.

---

## 🎯 Problem CodeMarket Solves

### 1. **Selling open‑source work is hard**

Developers cannot easily monetize templates or code snippets.

### 2. **No proof of authorship**

Anyone can copy a GitHub repo — but NFTs add permanent ownership.

### 3. **No unified code marketplace**

CodeMarket provides the infrastructure to tokenize source code.

### 4. **Digital rights management for code**

NFT metadata stores the GitHub repo URL, ensuring tamper‑proof licensing.

---

## 🛠️ Requirements & Tools

Before building or deploying, install:

### **Required Software**

* Rust (latest stable)
* Solana CLI (v1.18+)
* Anchor (v0.32.1)
* Node.js (16+)
* Yarn or NPM

### **Rust Dependencies (auto‑handled in Cargo.toml)**

* `anchor-lang = "0.32.1"`
* `anchor-spl = { version = "0.32.1", features = ["metadata"] }`

### **Solana Programs Used**

* SPL Token Program
* Metaplex Metadata Program
* Associated Token Program

---

## ⚙️ Architecture Overview

### **1. Smart Contract (Anchor Program)**

The core logic lives in `lib.rs`:

* Creates a new Mint account (NFT)
* Creates metadata using Metaplex
* Stores GitHub URL as URI
* Mints 1 NFT to the developer’s wallet

### **2. Metadata Layer**

Using Metaplex’s `CreateMetadataAccountsV3` instruction:

* Name → NFT Name
* Symbol → Collection/Project Symbol
* URI → GitHub Repo URL

This makes the NFT a "Code Token".

### **3. Client Script (JS/TS)**

Handles:

* Wallet connection
* PDA generation
* Anchor provider setup
* On‑chain instruction call

### **4. Frontend (React + Solana Wallet Adapter)**

Future support includes:

* Mint button
* Code preview
* NFT proof‑of-ownership display

---

## 🧩 System Design Diagram

```
User → React UI → Anchor Client JS → Solana RPC → CodeMarket Program

CodeMarket Program:
  ├─ Create Mint
  ├─ Create Metadata (GitHub URL)
  ├─ Create ATA
  └─ Mint 1 NFT to Developer
```

---

## 🏗️ Build & Test Commands

### 1. Install dependencies

```
cargo build-bpf
```

OR for Anchor:

```
anchor build
```

### 2. Start Local Validator

```
solana-test-validator
```

### 3. Deploy to localnet

```
anchor deploy
```

### 4. Run Tests

```
anchor test
```

### 5. Deploy to Devnet

```
solana config set --url devnet
anchor deploy



```
###  6 Mint token and get repo 
``` node mint.ts
/// tsx-node mint.ts 
```
---###
### declare_id!("3Qv8jFfWmPLnFY4vE48DULYtW9kXAmt3nk5nUgNvLj7M");


## 💡 Usage Flow

1. Developer builds a template or project.
2. Pushes code to GitHub.
3. Opens CodeMarket.
4. Enters:

   * NFT Name
   * Symbol
   * GitHub Repo URL
5. Clicks **Mint NFT**.
6. Smart contract mints 1 NFT → stored in wallet.
7. Developer can now:

   * Sell the NFT
   * Prove Ownership
   * List on marketplaces

---

## 🧾 Example NFT Metadata

```
{
  "name": "Animated Landing Page",
  "symbol": "CODE",
  "uri": "https://github.com/username/repo",
  "seller_fee_basis_points": 0,
  "properties": {}
}
```
### ui system digram :https://excalidraw.com/#json=Lrp2XnTQ2yglHWyZBURzr,TXVqDiZ0aLg3Y6KGCOQ7gQ
---
![alt text](image.png)
## 🔮 Future Enhancements

* On‑chain code hashing for originality proof
* Code license selection
* CodeMarket Marketplace
* Developer badges & verification
* Automatic repo snapshot storage (Arweave/IPFS)

---

## 🏁 Conclusion

CodeMarket bridges the gap between **open‑source development and digital asset ownership**.

It empowers developers to:

* Monetize templates
* Protect code ownership
* Create permanent proof of authorship
* Sell unique code assets as NFTs

If you need the **client script, frontend UI, or system diagram images**, just ask!
