pub mod import
{
	pub use
	{
		bytes          :: { Bytes, BytesMut                                                                 } ,
		futures        :: { channel::mpsc, future::FutureExt, stream::{ SplitSink, SplitStream, StreamExt } } ,
		futures_codec  :: { Framed                                                                          } ,
		serde          :: { Deserialize, Serialize                                                          } ,
		std            :: { convert::TryFrom, error::Error as ErrorTrait                                    } ,
		std            :: { fmt, future::Future, net::SocketAddr, pin::Pin                                  } ,
		thespis        :: { *                                                                               } ,
		thespis_remote :: { *, peer, service_map                                                            } ,
	};
}


use import::*;


#[ derive( Serialize, Deserialize, Debug, Clone, Copy ) ]
//
pub struct Ping( pub usize );


impl Message for Ping
{
	type Return = usize;
}


service_map!
(
	namespace:     remotes ;
	services : Ping    ;
);
