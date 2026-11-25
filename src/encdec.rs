use cipher::{
    Block, BlockSizeUser,
    array::{Array, ArraySize},
    block,
    inout::InOut,
};

pub(crate) fn encrypt<NB_ROUNDS: ArraySize, B: BlockSizeUser>(
    keys: &Array<Block<B>, NB_ROUNDS>,
    block: InOut<'_, '_, Block<B>>,
    nb_shares: u64,
) {
}

pub(crate) fn decrypt<NB_ROUNDS: ArraySize, B: BlockSizeUser>(
    keys: &Array<Block<B>, NB_ROUNDS>,
    block: InOut<'_, '_, Block<B>>,
    nb_shares: u64,
) {
}

pub(crate) fn sub_bytes<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn inv_sub_bytes<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn shift_rows<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn inv_shift_rows<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn mix_columns<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn inv_mix_columns<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn xor_round_key<B: BlockSizeUser>(key: &Block<B>, block: &mut [Block<B>]) {}

pub(crate) fn refresh_masks<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn multiplication<B: BlockSizeUser>(a: &mut [Block<B>], b: &[Block<B>]) {}
