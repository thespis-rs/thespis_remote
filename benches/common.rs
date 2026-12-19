//! This uses bounded channels and has the possibility to spawn each message forwarding on the executor
//! rather than awaiting.
//!
use
{
	async_executors :: AsyncStd               ,
	async_nursery   :: *                      ,
	futures         :: { FutureExt, SinkExt } ,
	futures_ringbuf :: *                      ,
	serde           :: *                      ,
	std::sync       :: Arc                    ,
	thespis         :: *                      ,
	thespis_impl    :: *                      ,
	thespis_remote  :: *                      ,
	tracing         :: *                      ,
};


service_map!
(
	namespace  : remote_ring ;
	wire_format: CborWF      ;
	services   : Counter     ;
);


pub struct ThespisRemoteRing
{
	nodes : Vec   < Addr         < ThespisRemoteNode > > ,
	output: Option< NurseryStream< ()                > > ,
}



impl ThespisRemoteRing
{
	// Create channels between all the nodes.
	//
	pub fn new( n: usize ) -> Self
	{
		let (nursery, output) = Nursery::new( AsyncStd );

		assert!( n > 1 );

		let mut nodes = Vec::with_capacity(n);

		// The connection between the last and the first node.
		//
		let (last_tx, last_rx) = Endpoint::pair( 64, 64 );

		// The first node
		//
		let (tx, mut next_rx) = Endpoint::pair( 64, 64 );

		nodes.push( ThespisRemoteNode::start( tx, last_rx, 1, n, nursery.clone() ) );


		// All but first and last.
		// Note that 1..1 does not do anything, so it works if n==2.
		//
		for id in 2..n
		{
			let (tx, rx) = Endpoint::pair( 64, 64 );

			nodes.push( ThespisRemoteNode::start( tx, next_rx, id, n, nursery.clone() ) );

			next_rx = rx;
		}


		// The last node
		//
		nodes.push( ThespisRemoteNode::start( last_tx, next_rx, n, n, nursery ) );

		Self { nodes, output: Some( output ) }
	}



	// Run the benchmark.
	//
	pub async fn run( &mut self )
	{
		debug!( "ThespisRemoteRing: start" );


		for node in self.nodes.iter_mut()
		{
			node.send( Start ).await.unwrap();
		}


		self.nodes.clear();
		self.output.take().unwrap().await;

		debug!( "ThespisRemoteRing: end" );
	}
}



// Each node will start by sending a 1 to the next node. When the counter has come back and
// been incremented by all nodes, the operation is complete.
//
#[ derive( Actor ) ]
//
pub struct ThespisRemoteNode
{
	tx      : Option< remote_ring::RemoteAddr > ,
	peer_out: Option< WeakAddr<Peer>          > ,
	id      : usize                             ,
	n       : usize                             ,
	handled : usize                             ,
}



impl ThespisRemoteNode
{
	pub fn start( tx: Endpoint, rx: Endpoint, id: usize, n: usize, nursery: Nursery<AsyncStd, ()> )

		-> Addr<ThespisRemoteNode>
	{
		// Create RemoteAddr to the next node.
		//
		let (peer_out, peer_out_mb, peer_out_addr) = CborWF::create_peer
		(
			format!( "Peer out for node {}", id ) ,
			tx                                    ,
			64                                    ,
			64                                    ,
			AsyncStd                              ,
			None                                  ,
			None                                  ,

		).unwrap();


		nursery.nurse( peer_out_mb.start( peer_out ).map( |_| () ) ).unwrap();

		let remote_addr = remote_ring::RemoteAddr::new( peer_out_addr.clone() );

		// Create ourself
		//
		let node = Self
		{
			tx      : Some( remote_addr   ) ,
			peer_out: Some( peer_out_addr ) ,
			id                              ,
			n                               ,
			handled : 0                     ,
		};

		let self_addr = Addr::builder( format!( "Node {}", id ) ).spawn( node, &nursery ).unwrap();


		// Set up services for incoming messages.
		//
		let (mut peer_in, peer_in_mb, _peer_in_addr) = CborWF::create_peer
		(
			format!( "Peer in for node {}", id ) ,
			rx                                   ,
			64                                   ,
			64                                   ,
			AsyncStd                             ,
			None                                 ,
			None                                 ,

		).unwrap();


		// Register ourself as handler.
		//
		let mut sm = remote_ring::Services::new();

		sm.register_handler::<Counter>( self_addr.clone_box() );

		peer_in.register_services( Arc::new(sm) );

		nursery.nurse( peer_in_mb.start( peer_in ).map( |_| () ) ).unwrap();

		// Return our address.
		//
		self_addr
	}
}


#[ derive( Serialize, Deserialize ) ]
//
pub struct Counter( usize, usize );


impl Message for Counter
{
	type Return = ();
}


pub struct Start;


impl Message for Start
{
	type Return = ();
}


impl Handler<Start> for ThespisRemoteNode
{
	#[ async_fn ] fn handle( &mut self, _msg: Start )
	{
		debug!( "ThespisRemoteNode {}: start", self.id );

		self.tx.as_mut().take().unwrap().send( Counter( self.id, 1 ) ).await.unwrap();
	}
}



impl Handler<Counter> for ThespisRemoteNode
{
	#[ async_fn ] fn handle( &mut self, mut msg: Counter )
	{
		debug!
		(
			"ThespisRemoteNode {}: counter: id: {}, count: {}",
			self.id, msg.0, msg.1
		);

		self.handled += 1;

		debug!( "ThespisRemoteNode {}: self.handled: {}", self.id, self.handled );


		if msg.1 < self.n
		{
			msg.1 += 1;

			debug!
			(
				"ThespisRemoteNode {}: sending: id: {}, count: {}",
				self.id, msg.0, msg.1
			);

			self.tx.as_mut().take().unwrap().send(msg).await.unwrap();
		}


		if self.handled == self.n
		{
			self.tx   = None;
			let close = peer::CloseConnection { remote: false, reason: "normal shutdown".to_string() };
			self.peer_out.take().unwrap().call( close ).await.unwrap();

			debug!( "ThespisRemoteNode {}: connection closed", self.id );
		}
	}
}
