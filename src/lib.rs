pub use cipher;
mod expand;

use cipher::{
    AlgorithmName, Block, BlockCipherDecClosure, BlockCipherDecrypt, BlockCipherEncClosure,
    BlockCipherEncrypt, BlockSizeUser, InOut, Key, KeyInit, KeySizeUser,
    array::{Array, ArraySize},
    consts::{self, U4, U10, U16, U24, U32},
};

use crate::expand::Aes128RoundKeys;

macro_rules! define_masked_aes_impl {
    (
        name = $name: ident,
        key_size = $key_size: ty,
        nb_shares = $nb_shares: ty,
        nb_rounds = $nb_rounds: ty,
        // expand_key = $expand_key: expr,
) => {
        struct $name {
            keys: $key_size,
        }

        impl $name {
            fn encrypt(keys: &Array<Block<Self>, $nb_rounds>, block: InOut<'_, '_, Block<Self>>) {
                let b = block.clone_in();
                let mut masked_b: Array<Block<Self>, $nb_shares> = Array::default();
                $name::init_shares(b, &mut masked_b);

                $name::add_round_key(&keys[0], &mut masked_b);

                let nb_rounds_usize = <$nb_rounds as ArraySize>::to_usize();
                for key in &keys[1..nb_rounds_usize - 2] {
                    $name::sub_bytes(&mut masked_b);
                    $name::shift_rows(&mut masked_b);
                    $name::mix_columns(&mut masked_b);
                    $name::add_round_key(key, &mut masked_b);
                }

                $name::sub_bytes(&mut masked_b);
                $name::shift_rows(&mut masked_b);
                add_round_key(&keys[$nb_rounds_usize - 1], &mut masked_b);
            }

            fn decrypt(
                keys: &Array<Block<Self>, $nb_rounds>,
                block: InOut<'_, '_, Block<Self>>,
                nb_shares: u64,
            ) {
            }

            fn sub_bytes(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn inv_sub_bytes(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn shift_rows(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn inv_shift_rows(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn mix_columns(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn inv_mix_columns(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn add_round_key(key: &Block<Self>, block: &mut Array<Block<Self>, $nb_shares>) {}

            fn init_shares(block: Block<Self>, masked_block: &mut Array<Block<Self>, $nb_shares>) {}

            fn refresh_masks(block: &mut Array<Block<Self>, $nb_shares>) {}

            fn multiplication(
                a: &mut Array<Block<Self>, $nb_shares>,
                b: &Array<Block<Self>, $nb_shares>,
            ) {
            }
        }

        impl BlockSizeUser for $name {
            type BlockSize = U16;
        }
    };
}

define_masked_aes_impl!(
    name = Aes128_4Shares,
    key_size = Aes128RoundKeys,
    nb_shares = U4,
    nb_rounds = U10,
);
