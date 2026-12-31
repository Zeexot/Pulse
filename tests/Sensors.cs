using System;
class Tests {
    static void Check(bool ok){if(!ok) throw new Exception("Invalid GPU sample");}
    static void Main(){
        var amd=new Reading();
        amd.Add("Temperature","GPU Core",68);amd.Add("Temperature","GPU Memory",81);
        amd.Add("Load","GPU Core",0);amd.Add("Load","D3D 3D",33);
        amd.Add("SmallData","GPU Memory Total",8192);amd.Add("SmallData","GPU Memory Used",2048);amd.Finish();
        Check(amd.Temp==68 && amd.Load==0 && amd.Total==8192 && amd.Used==2048);
        var intel=new Reading();
        intel.Add("Load","D3D 3D",75);intel.Add("Load","D3D Compute",7);
        intel.Add("SmallData","D3D Shared Memory Total",8192);intel.Finish();
        Check(intel.Load==75 && intel.Total<0 && intel.Temp<0);
        var arc=new Reading();
        arc.Add("Temperature","GPU Core",58);arc.Add("Load","GPU Core",99);
        arc.Add("SmallData","D3D Dedicated Memory Total",4096);arc.Add("SmallData","D3D Dedicated Memory Used",512);arc.Finish();
        Check(arc.Temp==58 && arc.Load==99 && arc.Used==512 && arc.Total==4096);
        Console.WriteLine("3 GPU fixtures passed");
    }
}
