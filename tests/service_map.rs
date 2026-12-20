// Tested:
//
// - ✔ Verify that the same      service, in a   different namespace has different service id.
// - ✔ Verify that a   different service, in the same      namespace has different service id.
// - ✔ Verify that the same      service, in the same      namespace but in different servicemap has identical sid
// - ✔ Test clone.
// - ✔ Test Debug.
// - ✔ Services::new registers the name of each service, for log output.
// - ✔ Two services with the same name, in different modules and namespaces, each get registered.
// - Test ServiceID::Debug
// - Test adding services at runtime.
//
mod common;

use common         :: *                           ;
use common::import :: { *, assert_eq, assert_ne } ;



mod a
{
	use crate::*;


	service_map!
	(
		namespace  : remotes     ;
		wire_format: CborWF ;
		services   : Add, Show   ;
	);


	service_map!
	(
		namespace  : others      ;
		wire_format: CborWF ;
		services   : Add         ;
	);
}



mod b
{
	use crate::*;


	service_map!
	(
		namespace  : remotes     ;
		wire_format: CborWF ;
		services   : Add         ;
	);
}



// Two different types with the same name, each in its own module and service map.
//
mod x
{
	use crate :: *                          ;
	use serde :: { Deserialize, Serialize } ;


	#[ derive( Serialize, Deserialize, Debug ) ]
	//
	pub struct Add( pub i64 );


	impl Message for Add
	{
		type Return = ();
	}


	service_map!
	(
		namespace  : xs     ;
		wire_format: CborWF ;
		services   : Add    ;
	);
}



mod y
{
	use crate :: *                          ;
	use serde :: { Deserialize, Serialize } ;


	#[ derive( Serialize, Deserialize, Debug ) ]
	//
	pub struct Add( pub i64 );


	impl Message for Add
	{
		type Return = ();
	}


	service_map!
	(
		namespace  : ys     ;
		wire_format: CborWF ;
		services   : Add    ;
	);
}



// Two services with the same name in different modules and namespaces get different service ids,
// and Services::new registers the name of each.
//
#[ test ]
//
fn same_name_different_module()
{
	let xsid = <x::Add as x::xs::Service>::sid();
	let ysid = <y::Add as y::ys::Service>::sid();

	assert_ne!( xsid, ysid );

	let _ = x::xs::Services::new();
	let _ = y::ys::Services::new();

	assert_eq!( ServiceID::service_name(xsid), Some("xs::Add") );
	assert_eq!( ServiceID::service_name(ysid), Some("ys::Add") );
}


// Services::new registers the name of each service, for log output.
//
#[ test ]
//
fn new_registers_service_names()
{
	let _ = a::remotes::Services::new();
	let _ = a::others::Services::new();

	assert_eq!( ServiceID::service_name(<Add as a::remotes::Service>::sid() ), Some("remotes::Add" ) );
	assert_eq!( ServiceID::service_name(<Show as a::remotes::Service>::sid()), Some("remotes::Show") );
	assert_eq!( ServiceID::service_name(<Add as a::others::Service>::sid()  ), Some("others::Add"  ) );
}


// Verify that the same service, in a different namespace has different service id.
//
#[ test ]
//
fn sid_diff_for_diff_ns()
{
	assert_ne!( <Add as a::remotes::Service>::sid(), <Add as a::others::Service>::sid() );
}


// Verify that a different service, in the same namespace has different service id.
//
#[ test ]
//
fn sid_diff_for_diff_service()
{
	assert_ne!( <Add as a::remotes::Service>::sid(), <Show as a::remotes::Service>::sid() );
}


// Verify that the same service in different servicemaps with the same namespace has identical sid
//
#[ test ]
//
fn sid_same_for_same_ns()
{
	assert_eq!( <Add as a::remotes::Service>::sid(), <Add as b::remotes::Service>::sid() );
}


// Test clone.
//
#[ async_std::test ]
//
async fn clone()
{
	// Create a service map
	//
	let sm     = add_show_sum();
	let serial = format!( "{:?}", sm );

	assert_eq!( serial, format!("{:?}", sm) );
}



// Test debug implementation.
// Fixes the output of the debug implementation. Mainly, this fixes the sid impl. If sid's change,
// that would be a breaking change, because people might be counting on them, especially if there
// would be programs written in other languages, because those would manually implement the wire protocol.
// Thus if this changes, you should bump a breaking change version.
//
#[ async_std::test ]
//
async fn debug()
{
	// Create mailbox for peer
	//
	let     (sum_addr, _) = Addr::<Sum>::builder( "for_debug" ).build();
	let mut sm            = remotes::Services::new();

	sm.register_handler::< Add  >( sum_addr.clone_box() );
	sm.register_handler::< Show >( sum_addr.clone_box() );

	// All tests from the same file seem to run in the same process, so sometimes
	// if the test for clone has run first, the ID will be 1.
	//
	let id = sum_addr.id();

	let txt = format!
	(
		"remotes::Services
{{
	Add  - sid: 0x6440cfd17c374646 - handler: id({}), name(for_debug)
	Sub  - sid: 0xfb47ad8f2083c565 - handler: none
	Show - sid: 0xcdd3781867767588 - handler: id({}), name(for_debug)
}}",
		id, id
	);

	assert_eq!( txt, format!("{:?}", sm) );
}



// Test debug implementation of ServiceID
//
#[ async_std::test ]
//
async fn debug_service_id()
{
	// Unfortunately we can only register the service in Services::new. TODO: document this.
	//
	let _sm = remotes::Services::new();
	use remotes::Service;
	assert_eq!( "ServiceID: remotes::Add (0x6440cfd17c374646)", format!("{:?}", Add::sid()) );
}
