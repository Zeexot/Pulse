using System;
using System.Diagnostics;
using System.IO.MemoryMappedFiles;
using LibreHardwareMonitor.Hardware;
[assembly:System.Reflection.AssemblyProduct("Pulse")]
[assembly:System.Reflection.AssemblyInformationalVersion("1.1.0")]
[assembly:System.Reflection.AssemblyVersion("1.1.0.0")]

internal class Reading {
    public float Temp=-1, Load=-1, Used=-1, Total=-1;
    public int Kind;
    float engine=-1, dedicated=-1, limit=-1;
    public void Add(string type,string name,float value) {
        if(float.IsNaN(value)||float.IsInfinity(value)||value<0) return;
        if(type=="Temperature" && name=="GPU Core" && value>0 && value<130) Temp=value;
        if(type=="Load" && value<=100) {
            if(name=="GPU Core") Load=value;
            else if(name.Contains("3D")||name.Contains("Compute")||name.Contains("Render")) engine=Math.Max(engine,value);
        }
        if(type!="SmallData") return;
        if(name=="GPU Memory Used") Used=value;
        if(name=="GPU Memory Total") Total=value;
        if(name=="D3D Dedicated Memory Used") dedicated=value;
        if(name=="D3D Dedicated Memory Total") limit=value;
    }
    public void Finish() {
        if(Load<0) Load=engine;
        if(Total<=0||Used<0||Used>Total){Used=dedicated;Total=limit;}
        if(Total<=0||Used<0||Used>Total){Used=-1;Total=-1;}
    }
    public static Reading From(IHardware h) {
        var g=new Reading();
        switch(h.HardwareType) {
            case HardwareType.GpuAmd:g.Kind=1;break;
            case HardwareType.GpuIntel:g.Kind=2;break;
            case HardwareType.GpuNvidia:g.Kind=3;break;
            default:return null;
        }
        h.Update();
        foreach(var s in h.Sensors) if(s.Value.HasValue) g.Add(s.SensorType.ToString(),s.Name,s.Value.Value);
        g.Finish();
        return g;
    }
}

class PulseSensor {
    static float Read(IHardware cpu) {
        cpu.Update();
        float fallback=-1;
        foreach(var s in cpu.Sensors) {
            if(s.SensorType!=SensorType.Temperature || !s.Value.HasValue) continue;
            float t=s.Value.Value;
            if(!(t>0 && t<130)) continue;
            if(s.Name.Contains("Tctl/Tdie")||s.Name=="CPU Package") return t;
            if(s.Name.Contains("Tdie")||s.Name.StartsWith("CPU Core #")) fallback=Math.Max(t,fallback);
        }
        return fallback;
    }
    static void Main(string[] args) {
        try {
            int pid;
            if(args.Length<1 || !int.TryParse(args[0],out pid))return;
            bool needGpu=Array.IndexOf(args,"gpu")>=0;
            bool needCpu=Array.IndexOf(args,"basic")<0;
            using(var parent=Process.GetProcessById(pid))
            using(var map=MemoryMappedFile.OpenExisting("Local\\PulseDataV1_"+pid))
            using(var view=map.CreateViewAccessor(0,32)) {
                var pc=new Computer {IsCpuEnabled=true,IsGpuEnabled=needGpu};
                try {
                    pc.Open();
                    int tick=0;
                    do {
                        float temp=-1;
                        var best=new Reading();
                        foreach(var h in pc.Hardware) {
                            try {
                                if(h.HardwareType==HardwareType.Cpu){
                                    if(needCpu) temp=Math.Max(temp,Read(h));
                                    else h.Update();
                                } else if(needGpu) {
                                    var g=Reading.From(h);
                                    if(g!=null && (best.Kind==0||g.Total>best.Total)) best=g;
                                }
                            } catch(Exception) { /* One missing adapter must not disable the CPU. */ }
                        }
                        view.Write(4,++tick);
                        System.Threading.Thread.MemoryBarrier();
                        view.Write(0,temp);
                        view.Write(8,best.Temp);view.Write(12,best.Load);
                        view.Write(16,best.Used);view.Write(20,best.Total);view.Write(24,best.Kind);
                        System.Threading.Thread.MemoryBarrier();
                        view.Write(4,++tick);
                    }while(!parent.WaitForExit(1000));
                } finally {pc.Close();}
            }
        } catch(Exception) {Environment.ExitCode=1;}
    }
}
