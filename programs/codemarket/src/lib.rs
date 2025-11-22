use anchor_lang::prelude::*;
use anchor_spl::{
    token::{Mint, Token, TokenAccount, MintTo},
    associated_token::AssociatedToken,
    metadata::{
        Metadata,
        ID as METADATA_PROGRAM_ID,
        CreateMetadataAccountsV3,
    }
};

declare_id!("3Qv8jFfWmPLnFY4vE48DULYtW9kXAmt3nk5nUgNvLj7M");

#[program]
pub mod codemarket {
    use super::*;

    pub fn mint_code_nft(
        ctx: Context<MintCodeNFT>,
        name: String,
        symbol: String,
        github_url: String, // saved in metadata URI
    ) -> Result<()> {

       
        
        anchor_spl::metadata::create_metadata_accounts_v3(
            CpiContext::new(
                ctx.accounts.metadata_program.to_account_info(),
                CreateMetadataAccountsV3 {
                    metadata: ctx.accounts.metadata.to_account_info(),
                    mint: ctx.accounts.mint.to_account_info(),
                    mint_authority: ctx.accounts.authority.to_account_info(),
                    payer: ctx.accounts.authority.to_account_info(),
                    update_authority: ctx.accounts.authority.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
            ),
            name,         
            github_url,    
            None,
            0,
            false,
            true,
            None,
            None,
            None,
        )?;

     
        let mint_cpi = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.nft_account.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        );

        anchor_spl::token::mint_to(mint_cpi, 1)?; // Mint exactly 1 NFT

        Ok(())
    }
}

#[derive(Accounts)]
pub struct MintCodeNFT<'info> {
    /// developer wallet
    #[account(mut)]
    pub authority: Signer<'info>,

    // -----------------------------
    // Mint Account (NFT mint)
    // -----------------------------
    #[account(
        init,
        payer = authority,
        mint::decimals = 0,
        mint::authority = authority,
        mint::freeze_authority = authority,
    )]
    pub mint: Account<'info, Mint>,

    // -----------------------------
    // ATA for NFT (who receives NFT)
    // -----------------------------
    #[account(
        init,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = authority,
    )]
    pub nft_account: Account<'info, TokenAccount>,

    // -----------------------------
    // Metadata PDA
    // -----------------------------
    /// CHECK: Metaplex metadata account
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    // Programs
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// CHECK: metaplex metadata program
    #[account(address = METADATA_PROGRAM_ID)]
    pub metadata_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
