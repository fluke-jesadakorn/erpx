//! Native Commerce product/party master owner writes.
pub use crate::adapters::commerce_masters::{
    MasterProbe, party_master_probe, product_master_probe, save_party_master, save_product_master,
};
pub use crate::domain::commerce_masters::{
    PartyInput, ProductInput, parse_party as parse_party_master,
    parse_product as parse_product_master,
};
