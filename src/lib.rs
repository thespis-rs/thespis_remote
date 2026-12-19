#![ cfg_attr( nightly, feature(doc_cfg)                                   ) ]
#![ doc = include_str!( "../README.md" )                                    ]
#![ doc     ( html_root_url = "https://docs.rs/thespis_remote"            ) ]
#![ forbid  ( unsafe_code                                                 ) ]
#![ deny    ( /*missing_docs,*/ bare_trait_objects                        ) ]
#![ allow   ( clippy::suspicious_else_formatting, clippy::type_complexity ) ]
// PeerErr is large (eg. its context). Making it smaller changes the public error type, which is
// still to be decided.
//
#![ allow( clippy::result_large_err ) ]

#![ warn
(
	anonymous_parameters          ,
	missing_copy_implementations  ,
	missing_debug_implementations ,
	nonstandard_style             ,
	rust_2018_idioms              ,
	single_use_lifetimes          ,
	trivial_casts                 ,
	trivial_numeric_casts         ,
	unreachable_pub               ,
	unused_extern_crates          ,
	unused_qualifications         ,
	variant_size_differences      ,
)]

    mod cbor_wf           ;
pub mod peer              ;
    mod relay_map         ;
    mod pub_sub           ;
    mod service_handler   ;
    mod service_map       ;
    mod service_map_macro ;
pub mod wire_format       ;

pub use
{
	cbor_wf         :: * ,
	peer            :: * ,
	pub_sub         :: * ,
	relay_map       :: * ,
	service_handler :: * ,
	service_map     :: * ,
	wire_format     :: * ,
};


// needed for macro
//
#[ doc( hidden ) ]
//
pub mod external_deps
{
	pub use futures;
	pub use tracing;
	pub use once_cell;
	pub use ciborium;
	pub use serde;
	pub use thespis;
	pub use thespis_impl;
	pub use paste;
	pub use parking_lot;
}


/// Deserialize a whole CBOR message. Unlike `ciborium::from_reader`, it fails when bytes are left
/// after the value: the message isn't what its service id claims.
//
#[ doc( hidden ) ]
//
pub fn cbor_from_slice<T: serde::de::DeserializeOwned>( mut bytes: &[u8] ) -> Option<T>
{
	let value = ciborium::from_reader( &mut bytes ).ok()?;

	bytes.is_empty().then_some( value )
}



// Import module. Avoid * imports here. These are all the foreign names that exist throughout
// the crate. They must all be unique.
// Separate use imports per enabled features.
//
mod import
{
	pub(crate) use
	{
		async_executors :: { JoinHandle, SpawnHandle, SpawnHandleExt            } ,
		async_nursery   :: { NurseExt, Nursery, NurseryStream                   } ,
		byteorder       :: { LittleEndian, ReadBytesExt, WriteBytesExt          } ,
		futures_timer   :: { Delay                                              } ,
		once_cell::sync :: { Lazy as SyncLazy                                   } ,
		parking_lot     :: { Mutex                                              } ,
		pharos          :: { Events, Observable, ObserveConfig, PharErr, Pharos } ,
		rand            :: { RngExt                                             } ,
		serde           :: { Deserialize, Serialize                             } ,
		thespis         :: { *                                                  } ,
		thespis_impl    :: { Addr, DynError, Mailbox, ThesErr, WeakAddr         } ,
		tokio::sync     :: { OwnedSemaphorePermit, Semaphore                    } ,
		tracing         :: { *                                                  } ,
		twox_hash       :: { XxHash64                                           } ,

		futures::
		{
			channel :: { mpsc::{ self, UnboundedSender as futUnboundSender }, oneshot } ,
			future  :: { FutureExt                                                    } ,
			pin_mut                                                                     ,
			prelude :: { Sink, Stream                                                 } ,
			sink    :: { SinkExt                                                      } ,
			stream  :: { FuturesUnordered, StreamExt                                  } ,
			AsyncRead                                                                   ,
			AsyncReadExt                                                                ,
			AsyncWrite                                                                  ,
		},

		std::
		{
			collections  :: { HashMap                } ,
			convert      :: { TryFrom, TryInto       } ,
			fmt                                        ,
			future       :: { Future                 } ,
			hash         :: { Hasher                 } ,
			io                                         ,
			marker       :: { PhantomData            } ,
			pin          :: { Pin                    } ,
			sync         :: { Arc                    } ,
			sync::atomic :: { AtomicU64, Ordering::* } ,
			task         :: { Context, Poll          } ,
			time         :: { Duration               } ,
		},
	};


	#[ cfg( test ) ]
	//
	pub(crate) use pretty_assertions::assert_eq;
}
