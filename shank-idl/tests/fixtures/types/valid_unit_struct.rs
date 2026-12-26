#[derive(BorshSerialize, BorshDeserialize)]
pub struct MyUnitStruct;

#[derive(BorshSerialize, BorshDeserialize)]
pub struct MyEmptyStruct {}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct MyStruct {
    pub marker: MyUnitStruct,
    pub field: u8,
}
