const anchor = require("@project-serum/anchor");
const { PublicKey, SystemProgram } = anchor.web3;
const { TOKEN_PROGRAM_ID } = require("@solana/spl-token");

(async () => {

    const provider = anchor.AnchorProvider.env();
    anchor.setProvider(provider);

    const idl = await anchor.Program.fetchIdl("3Qv8jFfWmPLnFY4vE48DULYtW9kXAmt3nk5nUgNvLj7M", provider);
    const program = new anchor.Program(idl, "3Qv8jFfWmPLnFY4vE48DULYtW9kXAmt3nk5nUgNvLj7M", provider);

    const githubUrl = "https://github.com/rahulpatle-sol/ytduck2.0.git";
    const name = "Yt video's  downloader in local ";
    const symbol = "CODE";

    const mintKey = anchor.web3.Keypair.generate();

    const metadataPda = (
        await PublicKey.findProgramAddressSync(
            [
                Buffer.from("metadata"),
                MetadataProgramID.toBuffer(),
                mintKey.publicKey.toBuffer(),
            ],
            MetadataProgramID
        )
    )[0];

    const ata = await spl.getOrCreateAssociatedTokenAccount(
        provider.connection,
        provider.wallet.payer,
        mintKey.publicKey,
        provider.wallet.publicKey
    );

    await program.methods
        .mintCodeNft(name, symbol, githubUrl)
        .accounts({
            authority: provider.wallet.publicKey,
            mint: mintKey.publicKey,
            nftAccount: ata.address,
            metadata: metadataPda,
            tokenProgram: TOKEN_PROGRAM_ID,
            metadataProgram: MetadataProgramID,
            systemProgram: SystemProgram.programId,
            rent: anchor.web3.SYSVAR_RENT_PUBKEY,
        })
        .signers([mintKey])
        .rpc();

})();
