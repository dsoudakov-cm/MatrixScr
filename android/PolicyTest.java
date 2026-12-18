package dev.matrixscr;
class PolicyTest {
    public static void main(String[] args) {
        assert Policy.fps(30,false,0)==30;
        assert Policy.fps(60,true,0)==15;
        assert Policy.fps(30,false,2)==15;
        assert Policy.fps(60,false,3)==10;
        assert Policy.fps(30,false,4)==1;
        assert Policy.quality(0x11223344,false,0)==0x11223344;
        assert Policy.quality(0x11223344,true,0)==0x11223341;
        assert Policy.quality(0x11223344,false,3)==0x11223340;
        assert Policy.brightness(25,true,22,0)==.05f;
        assert Policy.brightness(25,true,6,0)==.05f;
        assert Policy.brightness(25,true,7,0)==.25f;
        assert Policy.brightness(25,false,23,0)==.25f;
        assert Policy.brightness(25,false,12,3)==.05f;
        assert Policy.calm(0x14523544)==0x10020544;
        System.out.println("Policy checks passed");
    }
}
