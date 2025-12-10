import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Demo } from "../target/types/demo";

describe("demo", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const program = anchor.workspace.demo as Program<Demo>;
  
  const counter = anchor.web3.Keypair.generate();
  
  
  it("Is initialized!", async () => {
   

    // Add your test here.
    const tx = await program.methods.initialize()
      .accounts({
        user: provider.wallet.publicKey, //user is my solana cli
        counter: counter.publicKey,   //random counter account
      })
      .signers([counter])  //signer is the counter account
      .rpc();
    console.log("Your transaction signature", tx);
    console.log("Counter account address:", counter.publicKey.toBase58());
    let counterAccount = await program.account.counter.fetch(counter.publicKey);
    console.log("Counter account data:", counterAccount.counter.toString());
  });
  
  
  it("Is updated!", async () => {
    // Add your test here.
    const tx = await program.methods.update(new anchor.BN(20))
      .accounts({
        user: provider.wallet.publicKey,
        counter: counter.publicKey,   //random counter account
      })
      .rpc();
    console.log("Your transaction signature", tx);
    console.log("Counter account address:", counter.publicKey.toBase58());
    let counterAccount = await program.account.counter.fetch(counter.publicKey);
    console.log("Counter account data:", counterAccount.counter.toString());
  });
});
