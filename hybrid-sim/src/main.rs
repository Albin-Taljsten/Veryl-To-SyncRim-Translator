use std::rc::Rc;

use hybrid_sim::{PortType, generated_components::{TestBridge, Y_ID}, hybrid_simulator::{HybridSimulator, SyncRimToVerylMapping, VerylToSyncRimMapping}, load_veryl_bridge};
use syncrim::{common::{ComponentStore, Input, Simulator}, components::{CONSTANT_OUT_ID, Constant}, signal::SignalValue};

fn main() {
    let veryl_bridge = load_veryl_bridge("../codegen//veryl/src/test_bridge.veryl", "TestBridge").unwrap();

    let constant = Rc::new(
        Constant::new(
            "constant", 
            (0.0, 0.0), 
            SignalValue::Data(10),
        )
    );

    let veryl_proxy = Rc::new(
        TestBridge::new(
            "veryl_proxy", 
            (0.0, 0.0), 
            Input::new(
                "constant", 
                CONSTANT_OUT_ID,
            )    
        )
    );

    let store = ComponentStore{
        store: vec![
            constant,
            veryl_proxy,
        ]
    };

    let veryl_to_syncrim = vec![
            VerylToSyncRimMapping{
                veryl_port: "y".into(),
                syncrim_component: "veryl_proxy".into(),
                syncrim_output: Y_ID.into(),
                destination_type: PortType { width: 8, signed: false }
            }
        ];

        let syncrim_to_veryl = vec![
            SyncRimToVerylMapping{
                syncrim_component: "constant".into(), 
                syncrim_output: CONSTANT_OUT_ID.into(), 
                source_type: PortType {width: 8, signed: false}, 
                veryl_port: "a".into(),
            }
        ];
        let syncrim_sim = Simulator::new(store).unwrap();

        let mut hybrid_sim = HybridSimulator::new(syncrim_sim, veryl_bridge, veryl_to_syncrim, syncrim_to_veryl);
        
        println!("Constant: {:?}", hybrid_sim.syncrim.get_input_signal(&Input::new("constant", CONSTANT_OUT_ID)).get_value());
        println!("Veryl proxy: {:?}", hybrid_sim.syncrim.get_input_signal(&Input::new("veryl_proxy", Y_ID)).get_value());
        hybrid_sim.clock().unwrap();

        println!("Constant: {:?}", hybrid_sim.syncrim.get_input_signal(&Input::new("constant", CONSTANT_OUT_ID)).get_value());
        println!("Veryl proxy: {:?}", hybrid_sim.syncrim.get_input_signal(&Input::new("veryl_proxy", Y_ID)).get_value());

}