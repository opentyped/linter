import { renamed, run } from "../runtime/host/proc";
import proc from "../runtime/host/proc";

run("ls");
renamed();
proc.spawn();
