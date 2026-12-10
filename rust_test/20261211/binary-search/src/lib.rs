pub fn find(array: &[i32], key: i32) -> Option<usize> {
  if array.is_empty() {
    return None;
  }
  
  let mut searching_index = array.len() / 2;
  let mut start_index = 0;
  let mut end_index = array.len() - 1;
  
  loop {
    let searching_value = array[searching_index];
    
    if searching_value == key {
      return Some(searching_index);
    }

    if start_index == end_index {
      return None;
    }
    
    if searching_value < key {
      start_index = searching_index + 1;
      searching_index = (start_index + end_index) / 2; 
    } else {
      end_index = searching_index - 1;
      searching_index = (start_index + end_index) / 2;
    }
  }
}
