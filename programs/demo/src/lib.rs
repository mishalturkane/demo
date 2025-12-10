#![allow(unexpected_cfgs)]
#![allow(deprecated)]
use anchor_lang::prelude::*;

declare_id!("6hnSdwUP2zXoQak3Hi33KuuA6GpzZHYLgVXXUc3KZrg7");

#[program]
pub mod demo {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>)-> Result<()>{
        msg!("greeting from :{:?}",ctx.program_id);
        let counter = &mut ctx.accounts.counter;
        counter.counter = 0;
        msg!("counter initialized and counter is :{}", counter.counter);
        msg!("counter address is :{}",counter.key());
        msg!("signer is:{}",ctx.accounts.user.key());
        msg!("system program address is:{}",ctx.accounts.system_program.key());
        Ok(())
    }
    pub fn update(ctx: Context<Update>, amount: u64)-> Result<()>{
        let counter = &mut ctx.accounts.counter;
        counter.counter += amount;
        msg!("counter updated and counter is :{}", counter.counter);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        space = 8 + 8 
    )]
    pub counter: Account<'info, Counter>,
    
    pub system_program: Program<'info, System>,
}
#[account]
pub struct Counter{
    pub counter: u64,
}


#[derive(Accounts)]
pub struct Update<'info>{
    pub user: Signer<'info>,
    #[account(mut)]
    pub counter: Account<'info, Counter>,
}