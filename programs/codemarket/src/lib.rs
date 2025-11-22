use anchor_lang::prelude::*;
use anchor_spl::{
    token::{Mint, MintTo, Token, TokenAccount},
    associated_token::AssociatedToken,
};

// Metaplex Token Metadata
use mpl_token_metadata::{
    ID as METADATA_PROGRAM_ID,
    instructions::CreateMetadataAccountV3,
    types::DataV2,
};

declare_id!("3Qv8jFfWmPLnFY4vE48DULYtW9kXAmt3nk5nUgNvLj7M");

#[program]
pub mod codemarket {
    use super::*;

    pub fn mint_code_nft(
        ctx: Context<MintCodeNFT>,
        name: String,
        symbol: String,
        github_url: String,
    ) -> Result<()> {
        let data = DataV2 {
            name: name.clone(),
            symbol: symbol.clone(),
            uri: github_url.clone(),
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };

        let ix = CreateMetadataAccountV3 {
            metadata: ctx.accounts.metadata.key(),
            mint: ctx.accounts.mint.key(),
            mint_authority: ctx.accounts.authority.key(),
            payer: ctx.accounts.authority.key(),
            update_authority: ctx.accounts.authority.key(),
            system_program: ctx.accounts.system_program.key(),
            rent: ctx.accounts.rent.key(),
        }
        .instruction(data, false, true);

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.metadata.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.authority.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
                ctx.accounts.rent.to_account_info(),
            ],
        )?;

        // Mint NFT = 1 token
        let mint_cpi = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.nft_account.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        );

        anchor_spl::token::mint_to(mint_cpi, 1)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct MintCodeNFT<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        mint::decimals = 0,
        mint::authority = authority,
        mint::freeze_authority = authority
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = mint,
        associated_token::authority = authority
    )]
    pub nft_account: Account<'info, TokenAccount>,

    /// CHECK: PDA for metadata
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// CHECK: Metaplex program ID
    #[account(address = METADATA_PROGRAM_ID)]
    pub metadata_program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
