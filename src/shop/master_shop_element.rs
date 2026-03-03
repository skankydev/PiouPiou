

use crate::playing::proto_player::ProtoPlayer;

pub trait MasterShopElement {
	fn draw(&mut self, proto: &ProtoPlayer);
    fn buy(&mut self, proto: &mut ProtoPlayer) -> bool;
    fn select(&mut self);
	fn unselect(&mut self);
}