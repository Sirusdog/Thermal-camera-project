use std::vec;


#[derive(PartialEq, Eq)]
pub enum MenuTypes {
    MENU_USIZE = 0,
    MENU_ARR = 1,
    MENU_BOOL = 2,
    MENU_FLOAT = 3,
    MENU_EXIT = 4,
}

#[derive(PartialEq, Eq)]
pub enum ArbitTypes {
    AT_INT = 0,
    AT_BOOL = 1,
    AT_FLOAT = 2,
    AT_STRING = 3,
    AT_SPECIAL_STRING = 4,
    AT_USIZE = 5,
    AT_EMPTY = 6
}

pub struct ArbitraryType {
    // get pythoned idiot
    pub val: String,
    held_type: ArbitTypes,
    data_for: Option<String>,
}

impl ArbitraryType {
    pub fn new(val: String) -> Self {
        Self { val: val, held_type: ArbitTypes::AT_EMPTY, data_for: None }
    }
}

pub struct Dependancy { // Not currently implemented anywhere
    // ONLY used for array or boolean-type menu items
    depends_on: usize, // Which item number it actually depends on
    value_arr: Option<usize>,
    value_bool: Option<bool>
}

pub struct MenuItem {
    name: String,
    display_text: String,
    default_display_text: String,
    item_type: MenuTypes,

    current_usize: usize, // oh how i hate strongly typed languages
    current_bool: bool,
    current_float: f64,

    maximum_usize: usize,
    minimum_usize: usize,
    maximum_float: f64,
    minimum_float: f64,

    stepsize_usize: usize,
    stepsize_float: f64
} 

impl MenuItem {
    pub fn new_usize(name: String, display_text: String, 
        item_type: MenuTypes, current_usize: usize, 
        maxium_usize: usize, minimum_usize: usize, num_steps: usize) -> Self {
        Self {
            name: name,
            display_text: display_text,
            default_display_text: display_text,
            item_type: item_type,
            current_usize: current_usize,
            current_bool: false,
            current_float: -1.0,
            maximum_usize: maxium_usize,
            minimum_usize: minimum_usize,
            maximum_float: -1.0,
            minimum_float: -1.0,
            stepsize_usize: maxium_usize - minimum_usize / num_steps,
            stepsize_float: 0.0
        }
    }

    pub fn new_bool(name: String, display_text: String,
        item_type: MenuTypes, current_bool: bool) -> Self {
        Self {
            name: name,
            display_text: display_text,
            default_display_text: display_text,
            item_type: item_type,
            current_usize: 0,
            current_bool: current_bool,
            current_float: -1.0,
            maximum_usize: 0,
            minimum_usize: 0,
            maximum_float: 0.0,
            minimum_float: 0.0,
            stepsize_usize: 0,
            stepsize_float: 0.0
        }
    }

    pub fn new_float(name: String, display_text: String, 
        item_type: MenuTypes, current_float: f64,
        maximum_float: f64, minimum_float: f64, num_steps: f64) -> Self {
        Self {
            name: name,
            display_text: display_text,
            default_display_text: display_text,
            item_type: item_type,
            current_usize: 0,
            current_bool: false,
            current_float: current_float,
            maximum_usize: 0,
            minimum_usize: 0,
            maximum_float: maximum_float,
            minimum_float: minimum_float,
            stepsize_usize: 0,
            stepsize_float: (maximum_float - minimum_float) / num_steps
        }
    }

    pub fn get(&self) -> ArbitraryType {
        if (self.item_type == MenuTypes::MENU_USIZE) {
            
            return ArbitraryType { 
                val: self.current_usize.to_string(), 
                held_type: ArbitTypes::AT_USIZE, 
                data_for: None
            }
        }
        else if (self.item_type == MenuTypes::MENU_BOOL) {
            return ArbitraryType { 
                val: self.current_bool.to_string(), 
                held_type: ArbitTypes::AT_BOOL, 
                data_for: None
            }
        }
        else if (self.item_type == MenuTypes::MENU_FLOAT) {
            return ArbitraryType { 
                val: self.current_float.to_string(), 
                held_type: ArbitTypes::AT_FLOAT, 
                data_for: None
            }
        }
        else{
            panic!("Item type found for something not yet implemented in function get.")
        }
    }

    pub fn set(&mut self, val_in: ArbitraryType) {
        if (self.item_type == MenuTypes::MENU_USIZE) {
            self.current_usize = val_in.val.parse().unwrap();
        }
        else if (self.item_type == MenuTypes::MENU_BOOL) {
            self.current_bool = val_in.val.parse().unwrap();
        }
        else if (self.item_type == MenuTypes::MENU_FLOAT) {
            self.current_float = val_in.val.parse().unwrap();
        }
        else{
            panic!("Item type found for something not yet implemented in function get.")
        }
    }

    pub fn increment(&mut self) {
        if (self.item_type == MenuTypes::MENU_USIZE) {
            self.current_usize += self.stepsize_usize;
            if (self.current_usize > self.maximum_usize) {
                self.current_usize = self.minimum_usize
            }
        }
        else if (self.item_type == MenuTypes::MENU_BOOL) {
            self.current_bool = !self.current_bool;
        }
        else if (self.item_type == MenuTypes::MENU_FLOAT) {
            self.current_float += self.stepsize_float;
            if (self.current_float > self.maximum_float) {
                self.current_float = self.minimum_float
            }
        }
        else{
            panic!("Item type found for something not yet implemented in function get.")
        }
    }

    pub fn decrement(&mut self) {
        if (self.item_type == MenuTypes::MENU_USIZE) {
            self.current_usize -= self.stepsize_usize;
            if (self.current_usize < self.minimum_usize) {
                self.current_usize = self.minimum_usize
            }
        }
        else if (self.item_type == MenuTypes::MENU_BOOL) {
            self.current_bool = !self.current_bool;
        }
        else if (self.item_type == MenuTypes::MENU_FLOAT) {
            self.current_float -= self.stepsize_float;
            if (self.current_float < self.minimum_float) {
                self.current_float = self.maximum_float
            }
        }
        else{
            panic!("Item type found for something not yet implemented in function get.")
        }
    }

    //pub fn change_max(&mut self, new_max: ArbitraryType) {
    //    if (self.item_type == MenuTypes::MENU_USIZE) {
    //        self.maximum_usize = new_max.val.parse().unwrap();
    //        if (self.current_usize > self.maximum_usize) {
    //            self.current_usize = self.minimum_usize
    //        }
    //    }
    //    else if (self.item_type == MenuTypes::MENU_BOOL) {
    //        self.current_bool = !self.current_bool;
    //    }
    //    else if (self.item_type == MenuTypes::MENU_FLOAT) {
    //        self.maximum_usize = new_max.val.parse().unwrap();
    //        if (self.current_float > self.maximum_float) {
    //            self.current_float = self.minimum_float
    //        }
    //    }
    //    panic!("Item type found for something not yet implemented in function set.")
    //}

    pub fn update_display_text(&mut self, new_text: String) {
        self.display_text = new_text
    }

    pub fn get_display_text(&self) -> String {
        return self.display_text.clone()
    }

    pub fn reset_display_text(&mut self) {
        self.display_text = self.default_display_text
    }
    pub fn get_name(&self) -> String {
        return self.name.clone()
    }
}
