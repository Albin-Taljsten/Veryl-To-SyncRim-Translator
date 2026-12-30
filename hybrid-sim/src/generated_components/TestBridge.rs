#[cfg(feature = "gui-egui")]
use crate::common::EguiComponent;
use crate::common::*;
use log::*;
use num_enum::{IntoPrimitive, TryFromPrimitive};
use serde::{Deserialize, Serialize};
use std::{any::Any, cell::RefCell, collections::BTreeMap, convert::{Into, TryFrom}, ops::{Deref, Range}, rc::Rc};

pub const A_ID: &str = "a";
pub const Y_ID: &str = "y";

#[derive(Serialize, Deserialize, Clone)]
pub struct TestBridge {
    pub(crate) id: Id,
    pub(crate) pos: (f32, f32),
    pub(crate) a: Input,
}

#[typetag::serde]
impl Component for TestBridge {
    fn to_(&self) {
        trace!("TestBridge");
    }
    #[cfg(feature = "gui-egui")]
    fn dummy(&self, id: &str, pos: (f32, f32)) -> Box<Rc<dyn EguiComponent>> {
        let dummy_input = Input::new("dummy", "out");
        Box::new(Rc::new(TestBridge {
            id: id.to_string(),
            pos: (pos.0, pos.1),
            a: dummy_input.clone(),
        }))
    }
    fn get_id_ports(&self) -> (Id, Ports) {
        (
            self.id.clone(),
            Ports::new(
                vec![
                    &InputPort { port_id: A_ID.to_string(), input: self.a.clone() },
                ],
                OutputType::Combinatorial,
                vec![
                    Y_ID
                ],
            ),
        )
    }
    fn clock(&self, simulator: &mut Simulator) -> Result<(), Condition> {
        Ok(())
    }
    fn set_id_port(&mut self, target_port_id: Id, new_input: Input) {
        match target_port_id.as_str() {
            A_ID => self.a = new_input,
            _ => (),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl TestBridge {
    pub fn new(id: &str, pos: (f32, f32),
        a: Input,
    ) -> Self {
        TestBridge {
            id: id.to_string(),
            pos,
            a,
        }
    }
    pub fn rc_new(id: &str, pos: (f32, f32),
        a: Input,
    ) -> Rc<Self> {
        Rc::new(TestBridge::new(id, pos,
            a,
        ))
    }
}
