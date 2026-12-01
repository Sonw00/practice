#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
  if first_list.len() == second_list.len() {
    let is_equal = first_list.iter().enumerate().all(|(index, &element)| element == second_list[index]);

    if is_equal {
      return Comparison::Equal;
    }
  } else if first_list.len() > second_list.len() {
    if second_list.len() == 0 {
      return Comparison::Superlist;
    }
    
    let is_super = first_list.windows(second_list.len()).any(|window| window == second_list);
    if is_super {
      return Comparison::Superlist;
    }
  } else {
    if first_list.len() == 0 {
      return Comparison::Sublist;
    }
    
    let is_sub = second_list.windows(first_list.len()).any(|window| window == first_list);
    if is_sub {
      return Comparison::Sublist;
    }
  }

  return Comparison::Unequal;
}
