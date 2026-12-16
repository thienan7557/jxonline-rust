--description: 唐门江津村唐元 非任务对话
--author: yuanlan	
--date: 2003/3/12


function tmnpc13_Default()

UTask_tm = GetTask(2);

if (UTask_tm == 56) then  
	Say("Tam sư huynh có thể đi <color=Red>Hưởng Thủy động<color>, nghe nói có vài người bạn của huynh ở đó.", 0)
else
	Say("Cha mẹ ta mất sớm, nhờ người cậu nuôi nấng nên người, cậu là người thân thuộc nhất của ta.", 0)
end

end;


