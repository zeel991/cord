use super::*;
use crate::mock::*;
use crate::{
	AssetPaused, CredentialOf, FrozenHolders, HolderCountry, HolderCredential, IssuerStatus, PartialFreeze, TrustedIssuers,
};
use frame_support::assert_ok;
use frame_system::RawOrigin;

fn seed_issuer<T: crate::Config>(issuer: &T::AccountId) {
	TrustedIssuers::<T>::insert(issuer, IssuerStatus::Active);
}

fn seed_credential<T: crate::Config>(holder: &T::AccountId, issuer: &T::AccountId, country: u16) {
	seed_issuer::<T>(issuer);
	HolderCredential::<T>::insert(
		holder,
		CredentialOf {
			credential_hash: [0u8; 32],
			issuer: issuer.clone(),
			expires_at: None,
			revoked: false,
		},
	);
	HolderCountry::<T>::insert(holder, country);
}

#[test]
fn add_trusted_issuer_should_succeed() {
	new_test_ext().execute_with(|| {
		let issuer: <Test as frame_system::Config>::AccountId = 1u64.into();
		assert_ok!(Rwa::add_trusted_issuer(RawOrigin::Root.into(), issuer.clone()));
		assert_eq!(TrustedIssuers::<Test>::get(&issuer), Some(IssuerStatus::Active));
	});
}

#[test]
fn remove_trusted_issuer_should_succeed() {
	new_test_ext().execute_with(|| {
		let issuer: <Test as frame_system::Config>::AccountId = 1u64.into();
		seed_issuer::<Test>(&issuer);
		assert_ok!(Rwa::remove_trusted_issuer(RawOrigin::Root.into(), issuer.clone()));
		assert!(TrustedIssuers::<Test>::get(&issuer).is_none());
	});
}

#[test]
fn update_issuer_status_should_succeed() {
	new_test_ext().execute_with(|| {
		let issuer: <Test as frame_system::Config>::AccountId = 1u64.into();
		seed_issuer::<Test>(&issuer);
		assert_ok!(Rwa::update_issuer_status(
			RawOrigin::Root.into(),
			issuer.clone(),
			IssuerStatus::Suspended
		));
		assert_eq!(TrustedIssuers::<Test>::get(&issuer), Some(IssuerStatus::Suspended));
	});
}

#[test]
fn register_credential_should_succeed() {
	new_test_ext().execute_with(|| {
		let issuer: <Test as frame_system::Config>::AccountId = 1u64.into();
		let holder: <Test as frame_system::Config>::AccountId = 2u64.into();
		seed_issuer::<Test>(&issuer);

		let hash = [1u8; 32];
		let country: u16 = 356;

		assert_ok!(Rwa::register_credential(
			RawOrigin::Signed(issuer.clone()).into(),
			holder.clone(),
			hash,
			country,
			None,
		));

		let stored = HolderCredential::<Test>::get(&holder).expect("credential must exist");
		assert_eq!(stored.issuer, issuer);
		assert!(!stored.revoked);
	});
}

#[test]
fn revoke_credential_should_succeed() {
	new_test_ext().execute_with(|| {
		let issuer: <Test as frame_system::Config>::AccountId = 1u64.into();
		let holder: <Test as frame_system::Config>::AccountId = 2u64.into();
		seed_credential::<Test>(&holder, &issuer, 356);

		assert_ok!(Rwa::revoke_credential(RawOrigin::Signed(issuer).into(), holder.clone()));

		let stored = HolderCredential::<Test>::get(&holder).expect("credential must exist");
		assert!(stored.revoked);
	});
}

#[test]
fn set_address_frozen_freeze_should_succeed() {
	new_test_ext().execute_with(|| {
		let holder: <Test as frame_system::Config>::AccountId = 1u64.into();
		assert_ok!(Rwa::set_address_frozen(RawOrigin::Root.into(), holder.clone(), true));
		assert!(FrozenHolders::<Test>::get(&holder));
	});
}

#[test]
fn set_address_frozen_unfreeze_should_succeed() {
	new_test_ext().execute_with(|| {
		let holder: <Test as frame_system::Config>::AccountId = 1u64.into();
		FrozenHolders::<Test>::insert(&holder, true);
		assert_ok!(Rwa::set_address_frozen(RawOrigin::Root.into(), holder.clone(), false));
		assert!(!FrozenHolders::<Test>::get(&holder));
	});
}

#[test]
fn freeze_partial_should_succeed() {
	new_test_ext().execute_with(|| {
		let holder: <Test as frame_system::Config>::AccountId = 1u64.into();
		PartialFreeze::<Test>::insert(&holder, 500u128);
		assert_ok!(Rwa::freeze_partial(RawOrigin::Root.into(), holder.clone(), 1_000u128));
		assert_eq!(PartialFreeze::<Test>::get(&holder), 1_500u128);
	});
}

#[test]
fn unfreeze_partial_should_succeed() {
	new_test_ext().execute_with(|| {
		let holder: <Test as frame_system::Config>::AccountId = 1u64.into();
		PartialFreeze::<Test>::insert(&holder, 2_000u128);
		assert_ok!(Rwa::unfreeze_partial(RawOrigin::Root.into(), holder.clone(), 500u128));
		assert_eq!(PartialFreeze::<Test>::get(&holder), 1_500u128);
	});
}

#[test]
fn pause_asset_should_succeed() {
	new_test_ext().execute_with(|| {
		let asset_id = <Test as crate::Config>::AssetId::default();
		assert_ok!(Rwa::pause_asset(RawOrigin::Root.into(), asset_id));
		assert!(AssetPaused::<Test>::get(&asset_id));
	});
}

#[test]
fn unpause_asset_should_succeed() {
	new_test_ext().execute_with(|| {
		let asset_id = <Test as crate::Config>::AssetId::default();
		AssetPaused::<Test>::insert(&asset_id, true);
		assert_ok!(Rwa::unpause_asset(RawOrigin::Root.into(), asset_id));
		assert!(!AssetPaused::<Test>::get(&asset_id));
	});
}

#[test]
fn can_transfer_happy_path_should_succeed() {
	new_test_ext().execute_with(|| {
		let asset_id = <Test as crate::Config>::AssetId::default();
		let issuer_a: <Test as frame_system::Config>::AccountId = 1u64.into();
		let issuer_b: <Test as frame_system::Config>::AccountId = 2u64.into();
		let from: <Test as frame_system::Config>::AccountId = 3u64.into();
		let to: <Test as frame_system::Config>::AccountId = 4u64.into();
		seed_credential::<Test>(&from, &issuer_a, 356);
		seed_credential::<Test>(&to, &issuer_b, 356);

		let result = crate::Pallet::<Test>::can_transfer(&asset_id, &from, &to);
		assert!(result.is_ok());
	});
}

