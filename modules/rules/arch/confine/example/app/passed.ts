import { own, start } from "../runtime/host/proc";
import { exec } from "../runtime/host/proc";

start("ls", own);
exec("ls");
