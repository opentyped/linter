namespace App.Db
{
    public enum State { Ready }

    public partial class Part : System.IDisposable
    {
        public Part() {}
        public void First() { Second(); }
    }

    public class Part<T>
    {
        public void Second() {}
    }

    public class Taker : Pool, System.IDisposable
    {
        public State State;
        public void Take(Part<int> part) { System.Console.Write(State.Ready); }
        public void Plain(Part part) {}
    }
}
