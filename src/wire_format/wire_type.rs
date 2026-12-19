/// The kind of a message on the wire, see [`WireFormat::kind`](crate::WireFormat::kind).
//
#[ derive( Debug, Copy, Clone ) ]
//
pub enum WireType
{
	/// The remote reports an error about the connection or one of our messages. The service id is null.
	//
	ConnectionError,

	/// A message for one of our services that doesn't expect a response. The connection id is null.
	//
	IncomingSend,

	/// A message for one of our services that expects a response, with the connection id to answer to.
	//
	IncomingCall,

	/// The response to a call we made. The service id is full.
	//
	CallResponse,
}
