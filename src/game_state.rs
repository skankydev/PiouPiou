
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum GameState {
	MainMenu,
	Congratulations,
	Playing,
	GameOver,
	Victory,
	Credit,
	Options,
	Quit,
}