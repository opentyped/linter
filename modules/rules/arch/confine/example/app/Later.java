import java.util.function.Supplier;

class Later {
    Supplier<Object> make = ProcessBuilder::new;
}
