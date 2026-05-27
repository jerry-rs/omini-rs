use serde::{Deserialize, Serialize};

#[derive(Serialize,Debug,Deserialize,toasty::Model)]
pub(crate) struct User{
    #[auto]
    #[key]
    pub(crate) id:u64,
    #[unique]
    pub(crate) uid:i64,
    #[unique]
    pub(crate) username:String,
    pub(crate) nickname:Option<String>,
    #[serde(skip_serializing)]
    pub(crate) password:String,
    pub(crate) status:i8, // 0 - 禁止 ， 1- 正常
    pub(crate) created_at:Option<jiff::Timestamp>,
    pub(crate) updated_at:Option<jiff::Timestamp>
}