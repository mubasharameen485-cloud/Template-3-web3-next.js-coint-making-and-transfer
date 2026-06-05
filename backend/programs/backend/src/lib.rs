use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount, Transfer};
use anchor_spl::associated_token::AssociatedToken;

declare_id!("CjZyGx4CsecGqqNQkdCa8A71HTPzeDTEU2VaPNEQNpCg");

#[program]
pub mod backend {
    use super::*;

    // 1. COIN LAUNCH KARNA
    pub fn launch_coin(ctx: Context<LaunchCoin>, amount: u64) -> Result<()> {
        let cpi_accounts = MintTo {
            mint: ctx.accounts.mint_account.to_account_info(),
            to: ctx.accounts.user_ata.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        
        let actual_amount = amount * 1_000_000_000;
        token::mint_to(cpi_ctx, actual_amount)?;
        Ok(())
    }

    // 2. COIN TRANSFER KARNA
    pub fn transfer_coin(ctx: Context<TransferCoin>, amount: u64) -> Result<()> {
        let cpi_accounts = Transfer {
            from: ctx.accounts.sender_ata.to_account_info(),
            to: ctx.accounts.receiver_ata.to_account_info(),
            authority: ctx.accounts.sender.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        
        let actual_amount = amount * 1_000_000_000;
        token::transfer(cpi_ctx, actual_amount)?;
        Ok(())
    }
}

// ---------------------------------------------------
// ACCOUNTS VALIDATION
// ---------------------------------------------------

#[derive(Accounts)]
pub struct LaunchCoin<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(init, payer = user, mint::decimals = 9, mint::authority = user)]
    pub mint_account: Account<'info, Mint>,
    #[account(init_if_needed, payer = user, associated_token::mint = mint_account, associated_token::authority = user)]
    pub user_ata: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct TransferCoin<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,
    pub mint_account: Account<'info, Mint>,
    #[account(mut, associated_token::mint = mint_account, associated_token::authority = sender)]
    pub sender_ata: Account<'info, TokenAccount>,
    /// CHECK: Sirf address chahiye
    pub receiver: UncheckedAccount<'info>,
    #[account(init_if_needed, payer = sender, associated_token::mint = mint_account, associated_token::authority = receiver)]
    pub receiver_ata: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}