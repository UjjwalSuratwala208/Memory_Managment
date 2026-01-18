public class Main {

    static class LargeObject {
        int[] data = new int[1_000_000]; // heap allocation (~4MB)
    }

    private static void printMem(String label) {
        Runtime rt = Runtime.getRuntime();
        long used = rt.totalMemory() - rt.freeMemory();
        System.out.println(label + " | Used: " + (used / (1024 * 1024)) + " MB"
                + " | Total: " + (rt.totalMemory() / (1024 * 1024)) + " MB");
    }

    public static void main(String[] args) throws Exception {
        printMem("Start");

        for (int i = 0; i < 20; i++) {
            LargeObject obj = new LargeObject(); // allocated each loop
            if (i % 5 == 0) printMem("After alloc " + i);
        }

        // Ask GC politely (not guaranteed, but often works for demonstration)
        System.gc();
        Thread.sleep(500);

        printMem("After System.gc()");
        System.out.println("Objects created. GC will reclaim unreachable objects automatically.");
    }
}
