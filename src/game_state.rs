
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GameState {
	MainMenu,
	Setting,
	Playing,
	GameOver,
	Victory,
	Credit,
	Quite,
}