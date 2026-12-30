public class Fib {
    static final int RUNS = 10000;
    static final int N = 1000;
    static final int MOD = 1000000007;

    static int fib(int n) {
        int a = 0;
        int b = 1;

        for (int i = 0; i < n; i++) {
            int temp = (a + b) % MOD;
            a = b;
            b = temp;
        }

        return a;
    }

    public static void main(String[] args) {
        int checksum = 0;

        for (int i = 0; i < RUNS; i++) {
            checksum = (checksum + fib(N)) % MOD;
        }

        System.out.println(checksum);
    }
}
