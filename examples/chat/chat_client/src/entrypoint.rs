#![ allow( unused_imports, clippy::suspicious_else_formatting, clippy::needless_return ) ]

pub(crate) mod chat_form    ;
pub(crate) mod chat_window  ;
pub(crate) mod connect_form ;
pub(crate) mod e_handler    ;
pub(crate) mod color        ;
pub(crate) mod user_list    ;
pub(crate) mod user         ;
pub(crate) mod app          ;

use
{
	app          :: { App, Connected, Disconnect                                      } ,
	chat_form    :: { ChatForm, ChatResetEvt, ChatSubmitEvt                           } ,
	chat_window  :: { AnnounceNick, ChatMsg, ChatWindow, NewUser, PrintHelp, UserLeft } ,
	connect_form :: { ConnResetEvt, ConnSubmitEvt, ConnectForm                        } ,
	user         :: { ChangeNick, User, UserInfo                                      } ,
};



mod import
{
	pub(crate) use
	{
		async_executors      :: { Bindgen                                                                          } ,
		chat_format          :: { *                                                                                } ,
		futures              :: { channel::mpsc::{ unbounded, UnboundedReceiver, UnboundedSender }, future::ready  } ,
		futures              :: { prelude::*, select, stream::SplitStream, task::LocalSpawnExt, FutureExt          } ,
		gloo_events          :: { EventListener, EventListenerOptions                                              } ,
		js_sys               :: { Date, Math                                                                       } ,
		pharos               :: { Events, Observable, ObserveConfig                                                } ,
		pin_utils            :: { pin_mut                                                                          } ,
		regex                :: { Regex                                                                            } ,
		std                  :: { cell::RefCell, collections::HashMap, convert::{ TryFrom, TryInto }               } ,
		std                  :: { io, panic, pin::Pin, rc::Rc, sync::Arc, task::*                                  } ,
		thespis              :: { async_fn, async_fn_local, Actor, Address, Handler, Message, Return, ReturnNoSend } ,
		thespis_impl         :: { Addr, WeakAddr                                                                   } ,
		thespis_remote       :: { CborWF, Peer, PeerEvent, ServiceMap, WireFormat                                  } ,
		tracing              :: { *                                                                                } ,
		wasm_bindgen         :: { prelude::*, JsCast                                                               } ,
		wasm_bindgen_futures :: { spawn_local                                                                      } ,
		web_sys              :: { *, console::log_1 as dbg, Event, HtmlElement                                     } ,
		ws_stream_wasm       :: { *                                                                                } ,
	};
}



use
{
	// tracing_subscriber::fmt,
	// tracing_subscriber_wasm::MakeConsoleWriter,
	crate                         :: { import::*, color::*, e_handler::*, user_list::* } ,
	tracing_subscriber::fmt::format :: Pretty ,
	tracing_subscriber::fmt::time :: { UtcTime                                         } ,
	tracing_subscriber::prelude   :: { *                                               } ,
	tracing_web                   :: { performance_layer, MakeConsoleWriter            } ,
};



// Called when the wasm module is instantiated
//
#[ wasm_bindgen( start ) ]
//
pub async fn main() -> Result<(), JsValue>
{
	panic::set_hook( Box::new(console_error_panic_hook::hook) );

	// fmt()
	// 	.with_writer(
	// 		// To avoide trace events in the browser from showing their
	// 		// JS backtrace, which is very annoying, in my opinion
	// 		MakeConsoleWriter::default().map_trace_level_to(tracing::Level::DEBUG),
	// 	)
	// 	// For some reason, if we don't do this in the browser, we get
	// 	// a runtime error.
	// 	.with_ansi(false)
	// 	.without_time()
	// 	.init()
	// ;
	// Let's only log output when in debug mode
	//
	// #[ cfg( debug_assertions ) ]
	//
	// wasm_logger::init( wasm_logger::Config::new(log::Level::Trace).message_on_new_line() );
	//
	let fmt_layer = tracing_subscriber::fmt::layer()
		.with_ansi(false) // Only partially supported across browsers
		// .with_timer(UtcTime::rfc_3339()) // std::time is not available in browsers
		.without_time()
		.with_writer(MakeConsoleWriter) // write events to the console
		;
	let perf_layer = performance_layer().with_details_from_fields( Pretty::default() );


	tracing_subscriber::registry()

		.with( fmt_layer  )
		.with( perf_layer )
		.init(); // Install these as subscribers to tracing events
	let (app_addr, app_mb) = Addr::builder( "App" ).build();
	let app                = App::new( app_addr );

	app_mb.start_local(app).await;

	info!( "main function ends" );
	Ok(())
}



pub(crate) fn document() -> Document
{
	let window = web_sys::window().expect_throw( "no global `window` exists" );

	window.document().expect_throw( "should have a document on window" )
}


pub(crate) fn get_id( id: &str ) -> Element
{
	document()

		.get_element_by_id(  id                     )
		.expect_throw     ( &format!("find {}", id) )
}



// Return a random name
//
pub(crate) fn random_name() -> &'static str
{
	// I wanted to use the crate scottish_names to generate a random username, but
	// it uses the rand crate which doesn't support wasm for now, so we're just using
	// a small sample.
	//
	let list = vec!
	[
		"Aleeza", "Aoun", "Arya", "Azaan", "Ebony", "Emke", "Elena", "Hafsa", "Hailie", "Inaaya", "Iqra", "Kobi", "Noor",
		"Nora", "Nuala", "Orin", "Pippa", "Rhuaridh", "Salah", "Susheela", "Teya",
	];

	// pick one
	//
	list[Math::floor( Math::random() * list.len() as f64 ) as usize]
}
