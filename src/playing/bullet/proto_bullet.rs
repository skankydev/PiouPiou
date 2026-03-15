
#[derive(Copy, Clone, Debug)]
pub enum BulletType {
	Big,
	Massive,
	Rocket,
	Default,
}

pub struct ProtoBullet { 
	pub x : f32,
	pub y : f32,
	pub angle : f32,
	pub target : bool,
	pub topdown : bool,
	pub bullet_type : BulletType,
}

impl ProtoBullet {

	pub fn new(x: f32, y: f32, angle: f32) -> Self {
		ProtoBullet {
			x, y, angle,
			target: false,
			topdown:false,
			bullet_type: BulletType::Default,
		}
	}

	pub fn new_rocket(x: f32, y: f32, topdown:bool) -> Self {
		ProtoBullet {
			x, y, topdown,
			angle:0.0,
			target: true,
			bullet_type: BulletType::Rocket,
		}
	}

	pub fn new_target(x: f32, y: f32) -> Self {
		ProtoBullet {
			x, y,
			angle: 180.0,
			target: true,
			topdown:false,
			bullet_type: BulletType::Default,
		}
	}

	pub fn new_big(x: f32, y: f32, angle: f32) -> Self {
		ProtoBullet {
			x, y, angle,
			target: false,
			topdown:false,
			bullet_type: BulletType::Big,
		}
	}

	pub fn new_massive(x: f32, y: f32, angle: f32) -> Self {
		ProtoBullet {
			x, y, angle,
			target: false,
			topdown:false,
			bullet_type: BulletType::Massive,
		}
	}

}