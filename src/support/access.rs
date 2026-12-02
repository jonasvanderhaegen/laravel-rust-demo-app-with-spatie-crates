//! The application's roles and permissions, seeded by `seeders::roles`.

pub const MANAGE_USERS: &str = "manage users";
pub const VIEW_ACTIVITY: &str = "view activity";
pub const CREATE_POSTS: &str = "create posts";
pub const EDIT_ANY_POST: &str = "edit any post";
pub const PUBLISH_POSTS: &str = "publish posts";
pub const DELETE_ANY_POST: &str = "delete any post";

pub const PERMISSIONS: [&str; 6] = [
    MANAGE_USERS,
    VIEW_ACTIVITY,
    CREATE_POSTS,
    EDIT_ANY_POST,
    PUBLISH_POSTS,
    DELETE_ANY_POST,
];

pub const ADMIN: &str = "admin";
pub const EDITOR: &str = "editor";
pub const AUTHOR: &str = "author";

pub const ROLES: [(&str, &[&str]); 3] = [
    (ADMIN, &PERMISSIONS),
    (
        EDITOR,
        &[
            VIEW_ACTIVITY,
            CREATE_POSTS,
            EDIT_ANY_POST,
            PUBLISH_POSTS,
            DELETE_ANY_POST,
        ],
    ),
    (AUTHOR, &[CREATE_POSTS]),
];

pub fn is_role(name: &str) -> bool {
    ROLES.iter().any(|(role, _)| *role == name)
}
