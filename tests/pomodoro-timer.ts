import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PomodoroTimer } from "../target/types/pomodoro_timer";
import { expect } from "chai";

describe("pomodoro-timer", () => {
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);
  const program = anchor.workspace.PomodoroTracker as Program<PomodoroTimer>;

  let pomodoroStats;

  it("Initialize", async () => {
    pomodoroStats = anchor.web3.Keypair.generate();

    await program.methods
      .initialize()
      .accounts({
        pomodoroStats: pomodoroStats.publicKey,
        authority: provider.wallet.publicKey,
        // systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([pomodoroStats])
      .rpc();

    const stats = await program.account.pomodoroStats.fetch(pomodoroStats.publicKey);
    expect(stats.totalSessions.toNumber()).to.equal(0);
  });

  it("Complete a session", async () => {
    await program.methods
      .completeSession()
      .accounts({
        pomodoroStats: pomodoroStats.publicKey,
        // authority: provider.wallet.publicKey,
      })
      .rpc();

    const stats = await program.account.pomodoroStats.fetch(pomodoroStats.publicKey);
    expect(stats.totalSessions.toNumber()).to.equal(1);
  });
});
