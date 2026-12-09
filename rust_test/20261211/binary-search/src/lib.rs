pub fn find(array: &[i32], key: i32) -> Option<usize> {
  let mut cached_array = array.to_vec();
  let mut global_searching_index = cached_array.len() / 2;

  loop {
    if cached_array.is_empty() {
      return None;
    }

    let middle_index = cached_array.len() / 2;
    let searching_value = cached_array[middle_index];
    
    if searching_value == key {
      return Some(global_searching_index);
    }
    
    if searching_value < key {
      cached_array = cached_array.split_off(middle_index as usize + 1);
      global_searching_index += cached_array.len().div_ceil(2) + 1;
    } else {
      cached_array.split_off(middle_index as usize);
      global_searching_index -= cached_array.len() / 2 + 1;
    }
  }
}
