use crux_core::{
    App, Command,
    macros::effect,
    render::{RenderOperation, render},
};
use facet::Facet;
use serde::{Deserialize, Serialize};

#[derive(Facet, Serialize, Deserialize, Clone, Debug)]
#[repr(C)]
pub enum Event {
    Initialize,
}

#[effect(facet_typegen)]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
}

#[derive(Default)]
pub struct Model {
    greeting: String,
}

#[derive(Facet, Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ViewModel {
    pub greeting: String,
}

#[derive(Default)]
pub struct Tuner;

impl App for Tuner {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Initialize => model.greeting = "Hello, world!".into(),
        }
        render()
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel {
            greeting: model.greeting.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialization_renders_the_greeting() {
        let mut model = Model::default();
        Tuner
            .update(Event::Initialize, &mut model)
            .expect_only_render();
        assert_eq!(Tuner.view(&model).greeting, "Hello, world!");
    }
}
