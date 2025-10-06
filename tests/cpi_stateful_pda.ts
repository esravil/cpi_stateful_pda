import * as anchor from "@coral-xyz/anchor";
import { Program, setProvider, BN } from "@coral-xyz/anchor";
import { CpiStatefulPda } from "../target/types/cpi_stateful_pda";
import { Keypair, PublicKey, SystemProgram, sendAndConfirmTransaction, Transaction } from '@solana/web3.js';
import assert from "assert";

describe("cpi_stateful_pda", () => {
  // Configure the client to use the local cluster.
  // since this is test file, we dont need to set up connection. Everything is derived via provider in the anchor.toml in the root
  const provider = anchor.AnchorProvider.env();
  setProvider(provider);

  const wallet = provider.wallet as anchor.Wallet;
  const program = anchor.workspace.CpiStatefulPda as Program<CpiStatefulPda>;

  it("", async () => {

    // test instruction here

    // pda auth will be users root solana addy
    // create receiver + min airdrop + confirm tx

    const newAcc = new Keypair();

    const min = await provider.connection.getMinimumBalanceForRentExemption(0);
    const airdropSignature = await provider.connection.requestAirdrop(newAcc.publicKey, min); // rent exemption airdrop

    const { blockhash, lastValidBlockHeight } = await provider.connection.getLatestBlockhash();

    await provider.connection.confirmTransaction(

      { signature: airdropSignature, blockhash, lastValidBlockHeight },
      "confirmed"

    );

    const [pda] = PublicKey.findProgramAddressSync(

      [Buffer.from("pda"), wallet.publicKey.toBuffer()],
      program.programId,

    )

    await program.methods
      .initPda()
      .accounts({

        payer: wallet.publicKey,
        pdaAccount: pda,
        authority: wallet.publicKey,
        systemProgram: SystemProgram.programId,

      })
      .rpc(); // we dont include signers arr since the payer is == the provider wallet

    // now we have the pda, lets airdrop 1 sol for funding

    const lamports = 1_000_000;
    const ix = SystemProgram.transfer({ fromPubkey: wallet.publicKey, toPubkey: pda, lamports });
    await sendAndConfirmTransaction(provider.connection, new Transaction().add(ix), [wallet.payer]);

    // transfer finally
    const transferValue = new BN(500_000);

    const txSignature = await program.methods
      .solTransfer(transferValue)
      .accounts({

        pdaAccount: pda,
        authority: wallet.publicKey,
        recipient: newAcc.publicKey,
        systemProgram: SystemProgram.programId,

      })
      .rpc();

    // print solana.fm link to see localhost tx
    console.log(

      `\nTransaction signature:` + 
      `https://solana.fm/tx/${txSignature}?cluster=devnet-solana`

    )

  });


});
