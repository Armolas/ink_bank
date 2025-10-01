#![cfg_attr(not(feature = "std"), no_std, no_main)]

#[ink::contract]
mod ink_bank {
    use ink::{storage::Mapping};


    /// Defines the storage of your contract.
    /// Add new fields to the below struct in order
    /// to add new static storage fields to your contract.
    #[ink(storage)]
    pub struct InkBank {
        balances: Mapping<AccountId, u32>,
    }

    #[ink(event)]
    pub struct Minted {
        #[ink(topic)]
        to: AccountId,
        amount: u32,
    }

    #[ink(event)]
    pub struct Transferred {
        #[ink(topic)]
        from: AccountId,
        #[ink(topic)]
        to: AccountId,
        amount: u32,
    }

    impl InkBank {    
        /// Constructor that initializes the bank.
        #[ink(constructor)]
        pub fn new() -> Self {
            Self { balances: Mapping::new() }
        }


        /// A message that can be called on instantiated contracts.
        /// This one flips the value of the stored `bool` from `true`
        /// to `false` and vice versa.
        #[ink(message)]
        pub fn mint(&mut self, to: AccountId, amount: u32) {
            let current_balance = self.balances.get(to).unwrap_or(0);
            let new_balance = current_balance.saturating_add(amount);
            self.balances.insert(to, &new_balance);
            self.env().emit_event(Minted { to, amount });
        }

        /// Simply returns the current value of our `bool`.
        #[ink(message)]
        pub fn transfer(&mut self, to: AccountId, amount: u32) -> bool {
            let sender = self.env().caller();
            let current_caller_balance = self.balances.get(sender).unwrap_or(0);
            let current_recipient_balance = self.balances.get(to).unwrap_or(0);
            if current_caller_balance < amount {
                false
            } else {
                self.balances.insert(sender, &current_caller_balance.saturating_sub(amount));
                self.balances.insert(to, &current_recipient_balance.saturating_add(amount));
                self.env().emit_event(Transferred { from: sender, to, amount });
                true
            }
        }

        #[ink(message)]
        pub fn get_balance(&self, account: AccountId) -> u32 {
            self.balances.get(account).unwrap_or(0)
        }
    }

    
    // #[cfg(test)]
    // mod tests {
    //     /// Imports all the definitions from the outer scope so we can use them here.
    //     use super::*;

    //     /// We test if the default constructor does its job.
    //     #[ink::test]
    //     fn default_works() {
    //         let ink_bank = InkBank::default();
    //         assert_eq!(ink_bank.get(), false);
    //     }

    //     /// We test a simple use case of our contract.
    //     #[ink::test]
    //     fn it_works() {
    //         let mut ink_bank = InkBank::new(false);
    //         assert_eq!(ink_bank.get(), false);
    //         ink_bank.flip();
    //         assert_eq!(ink_bank.get(), true);
    //     }
    // }


    // /// This is how you'd write end-to-end (E2E) or integration tests for ink! contracts.
    // ///
    // /// When running these you need to make sure that you:
    // /// - Compile the tests with the `e2e-tests` feature flag enabled (`--features e2e-tests`)
    // /// - Are running a Substrate node which contains `pallet-contracts` in the background
    // #[cfg(all(test, feature = "e2e-tests"))]
    // mod e2e_tests {
    //     /// Imports all the definitions from the outer scope so we can use them here.
    //     use super::*;

    //     /// A helper function used for calling contract messages.
    //     use ink_e2e::ContractsBackend;

    //     /// The End-to-End test `Result` type.
    //     type E2EResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

    //     /// We test that we can upload and instantiate the contract using its default constructor.
    //     #[ink_e2e::test]
    //     async fn default_works(mut client: ink_e2e::Client<C, E>) -> E2EResult<()> {
    //         // Given
    //         let mut constructor = InkBankRef::default();

    //         // When
    //         let contract = client
    //             .instantiate("ink_bank", &ink_e2e::alice(), &mut constructor)
    //             .submit()
    //             .await
    //             .expect("instantiate failed");
    //         let call_builder = contract.call_builder::<InkBank>();

    //         // Then
    //         let get = call_builder.get();
    //         let get_result = client.call(&ink_e2e::alice(), &get).dry_run().await?;
    //         assert!(matches!(get_result.return_value(), false));

    //         Ok(())
    //     }

    //     /// We test that we can read and write a value from the on-chain contract.
    //     #[ink_e2e::test]
    //     async fn it_works(mut client: ink_e2e::Client<C, E>) -> E2EResult<()> {
    //         // Given
    //         let mut constructor = InkBankRef::new(false);
    //         let contract = client
    //             .instantiate("ink_bank", &ink_e2e::bob(), &mut constructor)
    //             .submit()
    //             .await
    //             .expect("instantiate failed");
    //         let mut call_builder = contract.call_builder::<InkBank>();

    //         let get = call_builder.get();
    //         let get_result = client.call(&ink_e2e::bob(), &get).dry_run().await?;
    //         assert!(matches!(get_result.return_value(), false));

    //         // When
    //         let flip = call_builder.flip();
    //         let _flip_result = client
    //             .call(&ink_e2e::bob(), &flip)
    //             .submit()
    //             .await
    //             .expect("flip failed");

    //         // Then
    //         let get = call_builder.get();
    //         let get_result = client.call(&ink_e2e::bob(), &get).dry_run().await?;
    //         assert!(matches!(get_result.return_value(), true));

    //         Ok(())
    //     }
    // }
}
