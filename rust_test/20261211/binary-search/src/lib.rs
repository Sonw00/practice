pub fn find(array: &[i32], key: i32) -> Option<usize> {
  let mut cached_array = array.to_vec();
  let mut searching_index = cached_array.len() / 2;

  loop {
    if cached_array.is_empty() {
      return None;
    }
    
    let searching_value = cached_array[searching_index];
    
    if searching_value == key {
      return Some(searching_index);
    }
    
    if searching_value < key {
      cached_array = cached_array.split_off(searching_index as usize + 1);
      searching_index += cached_array.len() / 2;
    } else {
      cached_array.split_off(searching_index as usize);
      searching_index = cached_array.len() / 2;
    }
  }
}
