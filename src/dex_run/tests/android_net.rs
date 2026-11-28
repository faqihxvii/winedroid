use super::super::*;
use super::helpers::*;

#[test]
fn builtin_android_net_network_callback_init_returns_void_from_connectivity_manager() {
    let program = DexProgram::new(Vec::new());
    let method = DexMethodId {
        class_descriptor: "Landroid/net/ConnectivityManager$NetworkCallback;".to_owned(),
        name: "<init>".to_owned(),
        proto: crate::dex::DexProto {
            shorty: "V".to_owned(),
            return_type: "V".to_owned(),
            parameters: Vec::new(),
        },
    };
    let callback =
        program.allocate_object("Landroid/net/ConnectivityManager$NetworkCallback;".to_owned());

    assert_eq!(
        program.invoke_builtin_method(&method, Some(&test_invocation(vec![callback]))),
        Some(DexExecutionResult::Void),
    );
}
