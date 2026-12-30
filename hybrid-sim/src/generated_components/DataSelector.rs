#[cfg(feature = "gui-egui")]
use crate::common::EguiComponent;
use crate::common::*;
use log::*;
use num_enum::{IntoPrimitive, TryFromPrimitive};
use serde::{Deserialize, Serialize};
use std::{any::Any, cell::RefCell, collections::BTreeMap, convert::{Into, TryFrom}, ops::{Deref, Range}, rc::Rc};

pub const O_DATA_ID: &str = "o_data";
pub const I_DATA_ID: &str = "i_data";
pub const I_SEL_ID: &str = "i_sel";

#[derive(Serialize, Deserialize, Clone)]
pub struct DataSelector {
    pub(crate) id: common::Id,
    pub(crate) pos: (f32, f32),
    pub(crate) i_data: Input,
    pub(crate) i_sel: Input,
}

#[typetag::serde]
impl Component for DataSelector {
    fn to_(&self) {
        trace!("DataSelector");
    }
    #[cfg(feature = "gui-egui")]
    fn dummy(&self, id: &str, pos: (f32, f32)) -> Box<Rc<dyn EguiComponent>> {
        let dummy_input = Input::new("dummy", "out");
        Box::new(Rc::new(DataSelector {
            id: id.to_string(),
            pos: (pos.0, pos.1),
            i_data: dummy_input.clone(),
            i_sel: dummy_input.clone(),
        }))
    }
    fn get_id_ports(&self) -> (Id, Ports) {
        (
            self.id.clone(),
            Ports::new(
                vec![
                    &InputPort { port_id: I_DATA_ID.to_string(), input: self.i_data.clone() },
                    &InputPort { port_id: I_SEL_ID.to_string(), input: self.i_sel.clone() },
                ],
                OutputType::Sequential,
                vec![
                    O_DATA_ID
                ],
            ),
        )
    }
    fn clock(&self, simulator: &mut Simulator) -> Result<(), Condition> {
        Ok(())
    }
    fn set_id_port(&mut self, target_port_id: Id, new_input: Input) {
        match target_port_id.as_str() {
            I_DATA_ID => self.i_data = new_input,
            I_SEL_ID => self.i_sel = new_input,
            _ => (),
        }
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl DataSelector {
    pub fn new(id: &str, pos: (f32, f32),
        i_data: Input,
        i_sel: Input,
    ) -> Self {
        DataSelector {
            id: id.to_string(),
            pos,
            i_data,
            i_sel,
        }
    }
    pub fn rc_new(id: &str, pos: (f32, f32),
        i_data: Input,
        i_sel: Input,
    ) -> Rc<Self> {
        Rc::new(DataSelector::new(id, pos,
            i_data,
            i_sel,
        ))
    }
}
