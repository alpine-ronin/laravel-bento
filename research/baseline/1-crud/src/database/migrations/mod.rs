use laravel::database::migrations::Migration;

mod m2026_01_01_000000_create_posts_table;

pub fn all() -> Vec<Box<dyn Migration>> {
    vec![Box::new(m2026_01_01_000000_create_posts_table::CreatePostsTable)]
}
