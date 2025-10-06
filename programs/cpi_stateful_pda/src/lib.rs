use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};
use anchor_lang::system_program;

declare_id!("8RaP9jrg6B3UX4opPQi5kvua4Vu1aR5qTvbCZkXq9yys");

#[program]
pub mod cpi_stateful_pda {
    use super::*;

    // ALL PDAS MUST BE INITIALIZED, WHETHER ITS STATEFUL (WITH DATA) OR STATELESS

    pub fn init_pda(_ctx: Context<InitPda>) -> Result<()> {


        Ok(())

    }

    pub fn sol_transfer(ctx: Context<SolTransfer>, amt: u64) -> Result<()> {

        let sender = ctx.accounts.pda_account.to_account_info();
        let auth = ctx.accounts.authority.to_account_info();
        let receiver = ctx.accounts.recipient.to_account_info();
        let system = ctx.accounts.system_program.to_account_info();

        let key = auth.key();

        let bump = ctx.bumps.pda_account;

        let signer_seeds: &[&[&[u8]]] = &[&[b"pda", key.as_ref(), &[bump]]];

        let cpi_context = CpiContext::new_with_signer(

            system,
            Transfer {

                from: sender,
                to: receiver,

            },
            signer_seeds

        );

        transfer(cpi_context, amt)?;

        Ok(())

    }

}



#[derive(Accounts)]
pub struct InitPda<'info> {

    // accountinfo and unchecked acct need /// CHECK: cmts or else build err

    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(

        init_if_needed, // need to update cargo.toml with feature like so: anchor-lang = { version = "0.31.1", features = ["init-if-needed"] }, for tests especially since pda already derived by local root wallet
        payer = payer,
        space = 0, // space is 0 bc no data stored in this acc
        seeds = [b"pda", authority.key().as_ref()],
        bump,
        owner = system_program::ID // ensure owner is system program. + requires you to anchor clean + reset validator via solana-test-validator -r or anchor test --reset (if not using validator locally alr)

    )]
    /// CHECK: This PDA is created in this instruction as a System account with 0 bytes.
    pub pda_account: AccountInfo<'info>, // cannot use SystemAccount for init struct, derive(Accounts) throws err for some reason

    /// CHECK: only used for seeding / auth
    pub authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,

}

#[derive(Accounts)]
pub struct SolTransfer<'info> {

    // pda is the sender of lamports
    #[account(

        mut,
        seeds = [b"pda", authority.key().as_ref()],
        bump

    )]
    pub pda_account: SystemAccount<'info>,

    pub authority: Signer<'info>, // this is the person who signs, we created the pda with this as dynamic ref.

    #[account(mut)]
    pub recipient: SystemAccount<'info>,

    pub system_program: Program<'info, System>,

}

#[error_code]
pub enum ErrorType {

    #[msg("Missing authority signature")]
    Unauthorized,

}
