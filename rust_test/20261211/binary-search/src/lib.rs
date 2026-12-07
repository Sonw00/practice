pub fn find(array: &[i32], key: i32) -> Option<usize> {
  let mut cached_array = array;

  loop {
    if cached_array.is_empty() {
      return None;
    }
    
    let middle_index = cached_array.len() / 2;
    let middle_value = cached_array[middle_index];
    
    if middle_value == key {
      return Some(middle_index);
    }
    
    if middle_value < key {
      cached_array = cached_array.split_off(middle_value + 1);
    } else {
      cached_array.split_off(middle_value);
    }
  }
}
