import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaFavoritesContract } from "../target/types/solana_favorites_contract";

describe("solana-favorites-contract", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.solanaFavoritesContract as Program<SolanaFavoritesContract>;

  const dataAcc = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from("favourites"),anchor.getProvider().wallet.publicKey.toBuffer()],program.programId);

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize(10, "red", ["reading"])
    .accounts({
      user: anchor.getProvider().wallet.publicKey
    })
    .rpc();

    console.log("Your transaction sigxnature", tx);
  });

  it("Is Printed",async ()=>{

    const tx = await program.methods.print()
    .accounts({
      user: anchor.getProvider().wallet.publicKey,
      dataAccount : dataAcc[0]
    })
    .rpc()

    const account = await program.account.favorites.fetch(dataAcc[0])
    console.log(`color:${account.color}, number:${account.number}, hobbies:${account.hobbies}`);
  })


});
