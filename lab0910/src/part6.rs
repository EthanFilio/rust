use std::collections::HashMap;

type Inventory = HashMap<String, u32>;

fn add_stock(inventory: &mut Inventory, name: String, amount: u32) {
    if amount > 0 {
        *inventory.entry(name).or_insert(0) += amount;
    }
}

#[test]
fn test_add_stock() {
    let mut inventory = Inventory::new();
    add_stock(&mut inventory, String::from("pen"), 3);
    add_stock(&mut inventory, String::from("pen"), 2);
    add_stock(&mut inventory, String::from("paper"), 4);
    assert_eq!(inventory.get("pen"), Some(&5));
    assert_eq!(inventory.get("paper"), Some(&4));
}

fn stock_of(inventory: &Inventory, name: &str) -> u32 {
    *inventory.get(name).ok_or(0).unwrap()
}

#[test]
fn test_stock_of() {
    let inventory = Inventory::from([
        (String::from("pen"), 5),
        (String::from("paper"), 2),
    ]);
    assert_eq!(stock_of(&inventory, "pen"), 5);
    assert_eq!(stock_of(&inventory, "paper"), 2);
}

fn take_stock(inventory: &mut Inventory, name: &str, amount: u32) -> bool {
    if amount == 0 {
        return true;
    }

    match inventory.get_mut(name) {
        None => false,
        Some(stock) if *stock < amount => false,
        Some(stock) if *stock == amount => {
            inventory.remove(name);
            true
        },
        Some(stock) => {
            *stock -= amount;
            true
        }

    }
}

#[test]
fn test_take_stock() {
    let mut inventory = Inventory::from([
        (String::from("pen"), 5),
        (String::from("paper"), 2),
    ]);
    assert!(take_stock(&mut inventory, "pen", 3));
    assert_eq!(stock_of(&inventory, "pen"), 2);
    assert_eq!(stock_of(&inventory, "paper"), 2);
}

fn transfer_stock(
    source: &mut Inventory,
    destination: &mut Inventory,
    name: &str,
    amount: u32,
) -> bool {
    if amount == 0 {
        return true;
    }

    if take_stock(source, name, amount) {
        add_stock(destination, name.to_string(), amount);
        true
    } else {
        false
    }
}

#[test]
fn test_transfer_stock() {
    let mut source = Inventory::from([(String::from("pen"), 5)]);
    let mut destination = Inventory::from([(String::from("pen"), 1)]);
    assert!(transfer_stock(&mut source, &mut destination, "pen", 3));
    assert_eq!(stock_of(&source, "pen"), 2);
    assert_eq!(stock_of(&destination, "pen"), 4);
}

fn inventory_report(inventory: &Inventory) -> Vec<(String, u32)> {
    let mut report = Vec::new();

    for (name, quantity) in inventory {
        report.push((name.clone(), *quantity));
    }
    report.sort();
    report
}

#[test]
fn test_inventory_report() {
    let inventory = Inventory::from([
        (String::from("pen"), 5),
        (String::from("ink"), 2),
        (String::from("paper"), 3),
    ]);
    assert_eq!(inventory_report(&inventory), vec![
        (String::from("ink"), 2),
        (String::from("paper"), 3),
        (String::from("pen"), 5),
    ]);
}