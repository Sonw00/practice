pub fn find(array: &[i32], key: i32) -> Option<usize> {  
  if array.is_empty() {
    return None;
  }
  
  let mut l = 0;
  let mut r = array.len() - 1;
  
  while l <= r {
    let m = l + (r - l) / 2;
    
    if array[m] < key {
      l = m + 1; 
    } else if array[m] > key {
      if m == 0 {
        return None;
      }
      r = m - 1;
    } else {
      return Some(m);
    }
  }
  return None;
}
