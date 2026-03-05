use facet::Facet;

// Minimal recursive type: Tree contains Vec<Tree>
#[derive(Debug, Clone, Facet)]
pub struct Tree {
    pub label: String,
    pub children: Vec<Tree>,
}

// Service that takes the recursive type as an argument
#[roam::service]
pub trait MyService {
    async fn process(&self, tree: Tree) -> String;
}

fn main() {
    let desc = my_service_service_descriptor();
    // This call stack-overflows:
    let _ts = roam_codegen::targets::typescript::generate_service(&desc);
    println!("Success (should not reach here)");
}
