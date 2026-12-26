use strum::IntoEnumIterator; // Trait required for .iter()
use strum_macros::EnumIter;  // Macro to derive iteration functionality

//Algorithm for L locations and V vacuums in any number
//Max possible states is (n_locations nPr n_vacuums)*(n_location_states)^(n_locations)
//Each location has the possibility of n location_states per location, each location has the
//possibility of permuting n_vacuums in combinations where order matters.
//Where 0 < n_vacuums <=n_locations, 0<n_locations, locations_states>0
#[derive(Debug,Clone,PartialEq,EnumIter)]
enum locations {
    L1,
    L2,
    L3 
}

#[derive(Debug,Clone,PartialEq,EnumIter)]
enum vacuums{
    V1,
    V2,
}

#[derive(Default,Debug,Clone,PartialEq,EnumIter)]
enum location_state{
    #[default]
    Dirty,Clean,

}

impl location_state{
    fn from_index(i: usize) -> Self {
        Self::iter()
            .nth(i)
            .unwrap()
    }
}

impl std::fmt::Display for location_state {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Customize how your type is represented as a string
        write!(f, "{}",self)
    }
}

impl locations {
    fn from_index(i: usize) -> Self {
        Self::iter()
            .nth(i)
            .unwrap()
    }
}

impl std::fmt::Display for locations {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Customize how your type is represented as a string
        write!(f, "{}",self)
    }
}

#[derive(Default,Debug, Clone,PartialEq)]
struct LocationState {
    location: Option<locations>,
    state: Option<location_state>
}


#[derive(Default,Debug,Clone,PartialEq)]
struct VacuumCleaner {
    id:usize,
    location: Option<locations>
}

fn get_location(i:usize,j:usize) -> LocationState {
    //println!("{},{}",i,j); 
    LocationState {
        location:Some(locations::from_index(i)),
        state:Some(location_state::from_index(j))
    }
    
}   

//Recursively generate location states based on where we are in our pointer
//stateDepth keeps track of how 
fn generate_location_states(states:&mut Vec<Vec<LocationState>>,mut state:Vec<LocationState>,i:usize ) -> &mut Vec<Vec<LocationState>> {


    //println!("{:?}",state);
//Init state is None,None,None

for (li,l) in locations::iter().enumerate(){

    //Only update state[li] if it is none 
    if state[li].location.is_none() && state[li].state.is_none() && li>=i {
        
        for (ci,c) in location_state::iter().enumerate(){

                // have location and now have a state 
                // Copy state to recursive form, and send it to next recursion  
                
                let mut state2 = state.clone();
                
                state2[li] = get_location(li,ci);
                 
                if li < locations::iter().len()-1{
                     generate_location_states(states,state2,li);
                }
                else if state2.iter().fold(true, |acc,ls| {
    
                    acc && !ls.location.is_none() && !ls.state.is_none()

                } ) == true {     
                        states.push(state2);
                }

        }

    }
    
}   

states

}

//For each vacuum cleaner, we must generate states for them.
//No two robots can occupy same room 
//Generate all vacuum states for one locations state
fn generate_vacuum_states <'a> (states:&'a mut Vec<(Vec<VacuumCleaner>,Vec<LocationState>)>, vacuum_cleaners:&Vec<VacuumCleaner>,location_state:&Vec<LocationState>, state:Vec<VacuumCleaner>, i:usize) -> &'a mut Vec<(Vec<VacuumCleaner>,Vec<LocationState>)> {
    if state.len()>=vacuum_cleaners.iter().len() {
        states.push((state,location_state.clone()));
        return states;
    }
 
    for (vi,v) in vacuum_cleaners.iter().enumerate() {
                
            //Check if state already has this vacuum cleaner ID 
            //If not, we then iterate our location state 
            
            if state.iter().find(|&vc| {
               vc.id == vi 
            }).is_none() && i<=vi {
	            for (li,l) in location_state.iter().enumerate(){
	                //We recursively find all combinations where vacuum cleaners are in different
	                //location states 
	                //We must return the function to find all combinations, sending the state vector of
	                //n vacuums, starting with 1 vacuum in the state vec.
	                //Once length state vacuum cleaners is == vecuum_cleaners length, we append this to
	                //states 
	                //println!("{}",li);
                        if state.iter().find(|&vc| {
                            vc.location == l.location
                        }).is_none() {
	                        let mut new_state = state.clone();	
		                new_state.push(VacuumCleaner {
	                            id:vi,
	                            location:l.location.clone()
	                        });

	    
                            generate_vacuum_states(states,vacuum_cleaners,location_state,new_state,vi);
                        }
	            }
            }
    }


    states

}

fn gen_ls(i:usize) -> Vec<LocationState> {
    
    let mut v = Vec::new();
    
    for j in 0..i {
    
        v.push(LocationState{location:None,state:None}); 

    }

    v
}   

fn gen_vs(i:usize) -> Vec<VacuumCleaner> {
    
    let mut v = Vec::new();
    
    for j in 0..i {
    
        v.push(VacuumCleaner{id:j,location:None}); 

    }

    v
}

//Generate tuples for each iteration
fn main() {
     
    let mut g = Vec::new();
    let ls = gen_ls(locations::iter().len());
    let vs = gen_vs(vacuums::iter().len());

    println!("All Vacuum Robot States for locations:{} and robots:{}",locations::iter().len(),vacuums::iter().len());
    generate_location_states(&mut g,ls,0);
    
    let mut v = Vec::new();
    
    for y in g.iter() {
	
	    generate_vacuum_states(&mut v,&vs,&y,Vec::new(),0);
	    
    }

    println!("States length:{}",v.len());

    for (i,x) in v.iter().enumerate() {
	        //println!("{}",i); 
	        //println!("{:?}",x);
                let v1 = [x.0.iter().enumerate().fold(String::from(""),|acc,(i,y)| {
                
                    
                    if i==x.0.iter().len()-1 {
                        acc+&format!(r"V{},{:?}",y.id+1,y.location.clone().unwrap())
                    }
                        
                    else{
                        acc+&format!(r"V{},{:?} ",y.id+1,y.location.clone().unwrap())
                    }
                    

                } ),
                x.1.iter().fold(String::from(""), |acc,y| acc+&format!(r"{:?},{:?} ",y.location.clone().unwrap(),y.state.clone().unwrap()) ) ];

                println!(r"{{{:?}}}",v1);
	    }
}


