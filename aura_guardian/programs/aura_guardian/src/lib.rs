use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    instruction::{AccountMeta, Instruction},
    program::invoke_signed,
};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

pub const OFFICIAL_MINT: Pubkey = pubkey!("7ZX3FAud62SKab6UB5DaEy6444enLB6A2WN32FXVd9gP");
pub const OFFICIAL_POOL: Pubkey = pubkey!("1JADXvp5mHw3URhWZEvLqWfSU1stBKK9xLWZ1NXbgtZ");
pub const TOKEN_2022_ID: Pubkey = pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

pub const AIRDROP_TRANCHE: u64 = 1_500; // 15.00 $AURA (2 decimals)
pub const MAX_TRANCHES: u8 = 5;         // 15 on Day 1 + 4 x 15 = 75.00 $AURA
pub const MONTHLY_AUTONOMOUS: u64 = 5_535_858; // 55,358.58 $AURA
pub const ANTI_DUMP_FEE_BPS: u16 = 9_000;      // 90% fee under $10.00
pub const MONTH_SECONDS: i64 = 2_592_000;      // 30 days

#[program]
pub mod aura_guardian {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.initialized = true;
        state.shield_active = false;
        state.last_autonomous_ts = Clock::get()?.unix_timestamp;
        state.bump = ctx.bumps.state;
        msg!("Aura Guardian Autonomous Protocol Initialized");
        Ok(())
    }

    pub fn sync_shield(ctx: Context<SyncShield>, sol_price_cents: u64) -> Result<()> {
        require_keys_eq!(ctx.accounts.mint.key(), OFFICIAL_MINT, AuraError::InvalidAccount);
        require_keys_eq!(ctx.accounts.pool.key(), OFFICIAL_POOL, AuraError::InvalidAccount);
        require_keys_eq!(ctx.accounts.token_program.key(), TOKEN_2022_ID, AuraError::InvalidAccount);

        let a_data = ctx.accounts.aura_vault.try_borrow_data()?;
        let s_data = ctx.accounts.sol_vault.try_borrow_data()?;
        require!(a_data.len() >= 72 && s_data.len() >= 72, AuraError::InvalidAccount);

        let a_res = u64::from_le_bytes(a_data[64..72].try_into().unwrap()) as u128;
        let s_res = u64::from_le_bytes(s_data[64..72].try_into().unwrap()) as u128;
        require!(a_res > 0, AuraError::InvalidAccount);

        let price_cents = (s_res * (sol_price_cents as u128) * 100) / (a_res * 1_000_000_000);
        let target_bps: u16 = if price_cents < 1_000 { ANTI_DUMP_FEE_BPS } else { 0 };
        let want_active = target_bps > 0;

        let state = &mut ctx.accounts.state;
        if state.shield_active != want_active {
            let mut ix_data = Vec::with_capacity(12);
            ix_data.push(26); // Token-2022 TransferFeeExtension
            ix_data.push(5);  // SetTransferFee
            ix_data.extend_from_slice(&target_bps.to_le_bytes());
            ix_data.extend_from_slice(&u64::MAX.to_le_bytes());

            let ix = Instruction {
                program_id: TOKEN_2022_ID,
                accounts: vec![
                    AccountMeta::new(ctx.accounts.mint.key(), false),
                    AccountMeta::new_readonly(state.key(), true),
                ],
                data: ix_data,
            };
            let seeds: &[&[u8]] = &[b"aura_state", &[state.bump]];
            invoke_signed(
                &ix,
                &[ctx.accounts.mint.to_account_info(), state.to_account_info()],
                &[seeds],
            )?;
            state.shield_active = want_active;
            msg!("Shield updated: {} bps", target_bps);
        }
        Ok(())
    }

    pub fn claim_airdrop(ctx: Context<ClaimAirdrop>) -> Result<()> {
        require_keys_eq!(ctx.accounts.mint.key(), OFFICIAL_MINT, AuraError::InvalidAccount);
        require_keys_eq!(ctx.accounts.token_program.key(), TOKEN_2022_ID, AuraError::InvalidAccount);

        let now = Clock::get()?.unix_timestamp;
        let receipt = &mut ctx.accounts.receipt;
        if receipt.tranches_claimed == 0 {
            receipt.tranches_claimed = 1;
            receipt.last_claim_ts = now;
        } else {
            require!(receipt.tranches_claimed < MAX_TRANCHES, AuraError::MaxClaimed);
            require!(now >= receipt.last_claim_ts + MONTH_SECONDS, AuraError::CooldownActive);
            receipt.tranches_claimed += 1;
            receipt.last_claim_ts = now;
        }

        let mut ix_data = Vec::with_capacity(10);
        ix_data.push(12); // TransferChecked
        ix_data.extend_from_slice(&AIRDROP_TRANCHE.to_le_bytes());
        ix_data.push(2);

        let ix = Instruction {
            program_id: TOKEN_2022_ID,
            accounts: vec![
                AccountMeta::new(ctx.accounts.vault.key(), false),
                AccountMeta::new_readonly(ctx.accounts.mint.key(), false),
                AccountMeta::new(ctx.accounts.user_ata.key(), false),
                AccountMeta::new_readonly(ctx.accounts.state.key(), true),
            ],
            data: ix_data,
        };
        let seeds: &[&[u8]] = &[b"aura_state", &[ctx.accounts.state.bump]];
        invoke_signed(
            &ix,
            &[
                ctx.accounts.vault.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.user_ata.to_account_info(),
                ctx.accounts.state.to_account_info(),
            ],
            &[seeds],
        )?;
        msg!("15.00 $AURA tranche claimed");
        Ok(())
    }

    pub fn autonomous_release(ctx: Context<AutonomousRelease>) -> Result<()> {
        require_keys_eq!(ctx.accounts.mint.key(), OFFICIAL_MINT, AuraError::InvalidAccount);
        require_keys_eq!(ctx.accounts.token_program.key(), TOKEN_2022_ID, AuraError::InvalidAccount);

        let now = Clock::get()?.unix_timestamp;
        let state = &mut ctx.accounts.state;
        require!(now >= state.last_autonomous_ts + MONTH_SECONDS, AuraError::CooldownActive);

        let mut ix_data = Vec::with_capacity(10);
        ix_data.push(12); // TransferChecked
        ix_data.extend_from_slice(&MONTHLY_AUTONOMOUS.to_le_bytes());
        ix_data.push(2);

        let ix = Instruction {
            program_id: TOKEN_2022_ID,
            accounts: vec![
                AccountMeta::new(ctx.accounts.auto_vault.key(), false),
                AccountMeta::new_readonly(ctx.accounts.mint.key(), false),
                AccountMeta::new(ctx.accounts.dest_vault.key(), false),
                AccountMeta::new_readonly(state.key(), true),
            ],
            data: ix_data,
        };
        let seeds: &[&[u8]] = &[b"aura_state", &[state.bump]];
        invoke_signed(
            &ix,
            &[
                ctx.accounts.auto_vault.to_account_info(),
                ctx.accounts.mint.to_account_info(),
                ctx.accounts.dest_vault.to_account_info(),
                state.to_account_info(),
            ],
            &[seeds],
        )?;
        state.last_autonomous_ts = now;
        msg!("55,358.58 $AURA released");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(init, payer = payer, space = 8 + 16, seeds = [b"aura_state"], bump)]
    pub state: Account<'info, GuardianState>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SyncShield<'info> {
    #[account(mut, seeds = [b"aura_state"], bump = state.bump)]
    pub state: Account<'info, GuardianState>,
    /// CHECK: Verified against OFFICIAL_MINT
    #[account(mut)]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Verified against OFFICIAL_POOL
    pub pool: UncheckedAccount<'info>,
    /// CHECK: Pool AURA vault
    pub aura_vault: UncheckedAccount<'info>,
    /// CHECK: Pool SOL vault
    pub sol_vault: UncheckedAccount<'info>,
    /// CHECK: Token-2022 program
    pub token_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct ClaimAirdrop<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(init_if_needed, payer = user, space = 8 + 16, seeds = [b"claim", user.key().as_ref()], bump)]
    pub receipt: Account<'info, ClaimReceipt>,
    #[account(seeds = [b"aura_state"], bump = state.bump)]
    pub state: Account<'info, GuardianState>,
    /// CHECK: Airdrop vault
    #[account(mut)]
    pub vault: UncheckedAccount<'info>,
    /// CHECK: User ATA
    #[account(mut)]
    pub user_ata: UncheckedAccount<'info>,
    /// CHECK: Mint
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Token-2022 program
    pub token_program: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AutonomousRelease<'info> {
    #[account(mut, seeds = [b"aura_state"], bump = state.bump)]
    pub state: Account<'info, GuardianState>,
    /// CHECK: Autonomous vault
    #[account(mut)]
    pub auto_vault: UncheckedAccount<'info>,
    /// CHECK: Destination vault
    #[account(mut)]
    pub dest_vault: UncheckedAccount<'info>,
    /// CHECK: Mint
    pub mint: UncheckedAccount<'info>,
    /// CHECK: Token-2022 program
    pub token_program: UncheckedAccount<'info>,
}

#[account]
pub struct GuardianState {
    pub initialized: bool,
    pub shield_active: bool,
    pub last_autonomous_ts: i64,
    pub bump: u8,
}

#[account]
pub struct ClaimReceipt {
    pub tranches_claimed: u8,
    pub last_claim_ts: i64,
}

#[error_code]
pub enum AuraError {
    #[msg("Invalid account")]
    InvalidAccount,
    #[msg("Maximum 75.00 $AURA claimed")]
    MaxClaimed,
    #[msg("30-day cooldown active")]
    CooldownActive,
}
