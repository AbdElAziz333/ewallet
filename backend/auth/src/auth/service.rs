use crate::auth::repository::AuthRepository;

#[derive(Clone)]
pub struct AuthService {
    repo: AuthRepository
}

impl AuthService {
    pub async fn login() {

    }

    pub async fn signup() {
        
    }

    pub async fn refresh() {

    }

    pub async fn logout() {
        
    }
}