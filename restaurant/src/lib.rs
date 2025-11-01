mod front_of_house;


    mod serving {
        fn take_order() {}
        fn serve_order() {}

        fn take_payment() {}
    }
}

mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        fruit: String
    }

    impl Breakfast {
        pub fn summer(toast : &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                fruit: String:from("peach"),

            }
        }
    }
}


mod customer {
    pub fn eat_at_restaurant() {
        super::hosting::add_to_waitlist();
    }
        
}
