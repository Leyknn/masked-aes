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
    let b = block.clone_in();
    let mut masked_b = [b; nb_shares];
    let nb_rounds = keys.len();

    add_round_key::<B>(&keys[0], &mut masked_b);

    for key in &keys[1..nb_rounds - 2] {
        sub_bytes::<B>(&mut masked_b);
        shift_rows::<B>(&mut masked_b);
        mix_columns::<B>(&mut masked_b);
        add_round_key::<B>(key, &mut masked_b);
    }

    sub_bytes::<B>(&mut masked_b);
    shift_rows::<B>(&mut masked_b);
    add_round_key::<B>(&keys[nb_rounds - 1], &mut masked_b);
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

pub(crate) fn add_round_key<B: BlockSizeUser>(key: &Block<B>, block: &mut [Block<B>]) {}

pub(crate) fn init_shares<B: BlockSizeUser>(block: Block<B>, masked_block: &mut [Block<B>]) {}

pub(crate) fn refresh_masks<B: BlockSizeUser>(block: &mut [Block<B>]) {}

pub(crate) fn multiplication<B: BlockSizeUser>(a: &mut [Block<B>], b: &[Block<B>]) {}
