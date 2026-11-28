    use chaikin_animation::{app, canvas};
    use macroquad::prelude::Conf;

    fn window_conf() -> Conf {
        canvas::window_conf()
    }

    #[macroquad::main(window_conf)]
    async fn main() {
        app::run().await;
    }
