# ⏰ Blockchain Pomodoro Tracker

A decentralized **focus timer and productivity tracker** built on the **Solana blockchain** using **Anchor** and **React.js**.  
Track your Pomodoro sessions, maintain streaks, and store progress permanently on-chain.

---

## 🧩 Overview

The **Blockchain Pomodoro Tracker** lets users record completed Pomodoro sessions directly on Solana.  
Each session completion updates the user’s on-chain profile and contributes to global productivity stats.

---

## 🧠 Architecture

<img width="1423" height="822" alt="image" src="https://github.com/user-attachments/assets/dbdceb46-97a3-4d76-88fe-16cf0177446f" />

---

**Layers:**
1. **Frontend (React/Next.js)**  
2. **Solana RPC Node**  
3. **Anchor Program (Rust)**

---

## 🧍‍♂️ User Stories

> User stories describe the features from a user’s point of view.

1. **As a new user**, I want to **initialize my profile**, so that my focus stats are tracked on-chain.  
2. **As a focused individual**, I want to **complete a Pomodoro session**, so that my total sessions and streak are updated.  
3. **As a regular user**, I want to **view my total sessions and streaks**, so I can stay motivated to focus daily.  
4. **As a user**, I want to **set a custom focus duration**, so that I can adapt the timer to my preferred session length.  
5. **As a returning user**, I want to **reset my Pomodoro counter**, so that I can start fresh or measure progress over a new goal period.  
6. **As a community member**, I want to **see the global stats**, so that I can view how productive the entire network is.  

---

## ⚙️ Features

| **Category** | **Feature** | **Description** |
|---------------|--------------|-----------------|
| 🔐 **Account** | Initialize Profile | Creates an on-chain account linked to the user’s wallet. |
| 🎯 **Sessions** | Complete a Session | Records a completed Pomodoro and updates stats. |
| ⏰ **Focus Time** | Set Focus Duration | Allows user to customize session length. |
| 📅 **Streaks** | Auto-updates | Tracks daily consistency and streaks. |
| 🔁 **Reset** | Reset Counter | Resets total sessions manually. |
| 🌐 **Global** | Global Stats | Aggregates total sessions of all users. |
| 🧭 **Wallet Integration** | Phantom / Solflare | Users can connect via Solana wallet adapters. |

---

## 🧩 On-Chain Program Methods (Anchor)

| Function | Description |
|-----------|--------------|
| `initialize_profile(ctx)` | Initializes user’s Pomodoro profile on-chain. |
| `complete_session(ctx)` | Increments session count and updates streak. |
| `reset_sessions(ctx)` | Resets user’s session count. |
| `set_focus_duration(ctx, new_duration: u16)` | Updates session length preference. |
| `update_streak(ctx)` | Internal streak logic called during session completion. |
| `update_global_stats(ctx)` | Internal logic to track total sessions globally. |

---

## 🧱 Local Setup

```bash
# Clone the repo
git clone https://github.com/<your-username>/blockchain-pomodoro-tracker.git
cd blockchain-pomodoro-tracker

# Install dependencies
yarn add

# Build and deploy Solana program locally
anchor build
anchor deploy

# Start frontend (React/Next.js)
npm run dev
```

TODO : need to build a frontend.

currently deployed on devnet with Program ID : 6F6mS7ZdaJddiamBmi63MrJKk9JKCjUZP68RKDq1zztE
 
