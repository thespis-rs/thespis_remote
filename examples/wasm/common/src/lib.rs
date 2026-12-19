pub mod import
{
	pub use
	{
		bytes          :: { Bytes, BytesMut        } ,
		futures_codec  :: Framed                     ,
		serde          :: { Deserialize, Serialize } ,
		thespis        :: *                          ,
		thespis_remote :: { *, peer, service_map   } ,

		std :: { convert::TryFrom, error::Error as ErrorTrait, fmt, future::Future, net::SocketAddr, pin::Pin } ,

		futures :: { channel::mpsc, future::FutureExt, stream::{ SplitSink, SplitStream, StreamExt } } ,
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
