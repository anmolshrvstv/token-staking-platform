#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, symbol_short, Symbol};

// Structure to track user's staking information
#[contracttype]
#[derive(Clone)]
pub struct StakeInfo {
    pub amount: u64,        // Amount of tokens staked
    pub stake_time: u64,    // Timestamp when tokens were staked
    pub rewards: u64,       // Accumulated rewards
}

// Mapping user address to their stake information
#[contracttype]
pub enum StakeBook {
    Stake(Address)
}

// Symbol for tracking total staked tokens
const TOTAL_STAKED: Symbol = symbol_short!("TOTAL_ST");

// Reward rate per second (example: 1 token per 100 seconds)
const REWARD_RATE: u64 = 1;
const REWARD_INTERVAL: u64 = 100;

#[contract]
pub struct TokenStakingContract;

#[contractimpl]
impl TokenStakingContract {
    
    // Function to stake tokens
    pub fn stake_tokens(env: Env, user: Address, amount: u64) {
        user.require_auth();
        
        if amount == 0 {
            log!(&env, "Stake amount must be greater than 0");
            panic!("Invalid stake amount");
        }
        
        let mut stake_info = Self::view_stake(env.clone(), user.clone());
        let current_time = env.ledger().timestamp();
        
        // Calculate pending rewards before updating stake
        if stake_info.amount > 0 {
            let time_elapsed = current_time - stake_info.stake_time;
            let pending_rewards = (stake_info.amount * time_elapsed * REWARD_RATE) / REWARD_INTERVAL;
            stake_info.rewards += pending_rewards;
        }
        
        // Update stake information
        stake_info.amount += amount;
        stake_info.stake_time = current_time;
        
        // Update total staked
        let mut total_staked: u64 = env.storage().instance().get(&TOTAL_STAKED).unwrap_or(0);
        total_staked += amount;
        
        // Store updated data
        env.storage().instance().set(&StakeBook::Stake(user.clone()), &stake_info);
        env.storage().instance().set(&TOTAL_STAKED, &total_staked);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tokens staked successfully. Amount: {}", amount);
    }
    
    // Function to unstake tokens
    pub fn unstake_tokens(env: Env, user: Address, amount: u64) {
        user.require_auth();
        
        let mut stake_info = Self::view_stake(env.clone(), user.clone());
        
        if stake_info.amount == 0 {
            log!(&env, "No tokens staked");
            panic!("No tokens to unstake");
        }
        
        if amount > stake_info.amount {
            log!(&env, "Insufficient staked balance");
            panic!("Insufficient staked balance");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Calculate and add pending rewards
        let time_elapsed = current_time - stake_info.stake_time;
        let pending_rewards = (stake_info.amount * time_elapsed * REWARD_RATE) / REWARD_INTERVAL;
        stake_info.rewards += pending_rewards;
        
        // Update stake amount
        stake_info.amount -= amount;
        stake_info.stake_time = current_time;
        
        // Update total staked
        let mut total_staked: u64 = env.storage().instance().get(&TOTAL_STAKED).unwrap_or(0);
        total_staked -= amount;
        
        // Store updated data
        env.storage().instance().set(&StakeBook::Stake(user.clone()), &stake_info);
        env.storage().instance().set(&TOTAL_STAKED, &total_staked);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tokens unstaked successfully. Amount: {}", amount);
    }
    
    // Function to claim accumulated rewards
    pub fn claim_rewards(env: Env, user: Address) -> u64 {
        user.require_auth();
        
        let mut stake_info = Self::view_stake(env.clone(), user.clone());
        let current_time = env.ledger().timestamp();
        
        if stake_info.amount == 0 && stake_info.rewards == 0 {
            log!(&env, "No rewards to claim");
            panic!("No rewards available");
        }
        
        // Calculate pending rewards
        let time_elapsed = current_time - stake_info.stake_time;
        let pending_rewards = (stake_info.amount * time_elapsed * REWARD_RATE) / REWARD_INTERVAL;
        let total_rewards = stake_info.rewards + pending_rewards;
        
        // Reset rewards and update stake time
        stake_info.rewards = 0;
        stake_info.stake_time = current_time;
        
        // Store updated data
        env.storage().instance().set(&StakeBook::Stake(user.clone()), &stake_info);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Rewards claimed: {}", total_rewards);
        total_rewards
    }
    
    // Function to view stake information for a user
    pub fn view_stake(env: Env, user: Address) -> StakeInfo {
        let key = StakeBook::Stake(user);
        
        env.storage().instance().get(&key).unwrap_or(StakeInfo {
            amount: 0,
            stake_time: 0,
            rewards: 0,
        })
    }
}