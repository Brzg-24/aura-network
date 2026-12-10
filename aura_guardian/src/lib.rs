use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, Mint, TokenAccount, TokenInterface, TransferChecked,
    spl_token_2022::extension::transfer_fee::instruction::set_transfer_fee,
};
use anchor_lang::solana_program::program::invoke_signed;

declare_id!("6h4uwV5FkN3gTVnm3pKvfAmH4FCBcPLjMpB4FAepY3Q3");

pub const OFFICIAL_MINT: Pubkey = pubkey!("7ZX3FAud62SKab6UB5DaEy6444enLB6A2WN32FXVd9gP");
pub const AIRDROP_AMOUNT: u64 = 7_500; // 75.00 $AURA (2 decimals)
pub const ANTI_DUMP_FEE_BPS: u16 = 9_000; // 90%

#[program]
pub mod aura_guardian {
    use super::*;

    pub fn initialize_guardian(ctx: Context<InitializeGuardian>, oracle_authority: Pubkey) -> Result<()> {
        let state = &mut ctx.accounts.guardian_state;
        state.authority = oracle_authority;
        state.total_claimed_users = 0;
        state.shield_active = false;
        state.bump = ctx.bumps.guardian_state;
        Ok(())
    }

    pub fn sync_anti_dump_shield(ctx: Context<SyncShield>, current_price_cents: u64) -> Result<()> {
        let state = &mut ctx.accounts.guardian_state;
        let target_bps = if current_price_cents < 1_000 { ANTI_DUMP_FEE_BPS } else { 0 };
        let is_active = target_bps > 0;

        if state.shield_active != is_active {
            let ix = set_transfer_fee(
                &ctx.accounts.token_program.key(),
                &ctx.accounts.mint.key(),
                &state.key(),
                &[],
                target_bps,
                u64::MAX,
            )?;
            let seeds = &[b"guardian_state".as_ref(), &[state.bump]];
            invoke_signed(
                &ix,
                &[
                    ctx.accounts.mint.to_account_info(),
                    state.to_account_info(),
                ],
                &[seeds],
            )?;
            state.shield_active = is_active;
        }
        Ok(())
    }

    pub fn claim_airdrop(ctx: Context<ClaimAirdrop>) -> Result<()> {
        let state = &mut ctx.accounts.guardian_state;
        let receipt = &mut ctx.accounts.claim_receipt;
        require!(!receipt.claimed, ErrorCode::AlreadyClaimed);

        let seeds = &[b"guardian_state".as_ref(), &[state.bump]];
        let signer = &[&seeds[..]];

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.airdrop_vault.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: state.to_account_info(),
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer,
        );
        token_interface::transfer_checked(cpi_ctx, AIRDROP_AMOUNT, 2)?;

        receipt.user = ctx.accounts.user.key();
        receipt.claimed = true;
        state.total_claimed_users += 1;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeGuardian<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + 32 + 8 + 1 + 1,
        seeds = [b"guardian_state"],
        bump
    )]
    pub guardian_state: Account<'info, GuardianState>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SyncShield<'info> {
    #[account(mut, seeds = [b"guardian_state"], bump = guardian_state.bump)]
    pub guardian_state: Account<'info, GuardianState>,
    #[account(mut, address = OFFICIAL_MINT)]
    pub mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct ClaimAirdrop<'info> {
    #[account(mut, seeds = [b"guardian_state"], bump = guardian_state.bump)]
    pub guardian_state: Account<'info, GuardianState>,
    #[account(
        init,
        payer = user,
        space = 8 + 32 + 1,
        seeds = [b"claim", user.key().as_ref()],
        bump
    )]
    pub claim_receipt: Account<'info, ClaimReceipt>,
    #[account(address = OFFICIAL_MINT)]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub airdrop_vault: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct GuardianState {
    pub authority: Pubkey,
    pub total_claimed_users: u64,
    pub shield_active: bool,
    pub bump: u8,
}

#[account]
pub struct ClaimReceipt {
    pub user: Pubkey,
    pub claimed: bool,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Bu cuzdan daha once 75 $AURA airdrop hakki kullandi.")]
    AlreadyClaimed,
}
