-- 昆仑 弟子 童夕颜 入门任务
-- by：Dan_Deng(2003-07-30)

function main()
	UTask_kl = GetTask(9)
	Uworld31 = GetByte(GetTask(31),2)
	if (Uworld31 == 10) then
		if (HaveItem(8) == 1) then
			Talk(2,"Uworld31_get_Monkey","Tiểu thư! Con Kim Tơ Hầu này dễ thương quá! Tặng cho cô đấy!","Từ giờ đã có người chơi với ta rồi! Hihi! Dễ thương quá! Ta mang cho cha ta xem!")
		else
			Talk(1,"","Bắt khỉ có dễ không?")
		end
	elseif (Uworld31 == 0) and (GetFaction() ~= "昆仑派") and (GetLevel() >= 10) then		--入门任务
		Say("Ta từ bé đến lớn vẫn chưa ra khỏi Côn Lôn, cha ta nói người bên ngoài rất xấu, không cho ta qua lại với những người đó! Ta cô đơn đến chết được! Nghe nói rừng 'Khoái Hoạt' có rất nhiều khỉ, nếu có được 1 con Kim tơ hầu chơi với ta thì tốt biết chừng nào! Ngươi có thể bắt cho ta 1 con không",2,"Không thành vấn đề!/enroll_get_yes","Ta có thể không có thời gian đi bắt khỉ /enroll_get_no")
	elseif (Uworld31 >= 20) then
		Talk(1,"","Kim Tơ hầu thực là dễ thương! Ta rất thích nó!")
	else
		Talk(1,"","Thế giới bên ngoài như thế nào nhỉ?")
	end
end;

function Uworld31_get_Monkey()
	DelItem(8)
	Uworld31 = SetByte(GetTask(31),2,20)
	SetTask(31,Uworld31)
	Msg2Player("Đồng Tịch Nhan rất thích nhận con Kim Tơ Hầu mà bạn đã bắt được. ")
	AddNote("Đồng Tịch Nhan rất thích nhận con Kim Tơ Hầu mà bạn đã bắt được. ")
end

function enroll_get_yes()
	Talk(1,"","Bắt 1 con khỉ có gì là khó! Ta sẽ đi bắt đây!")
	Uworld31 = SetByte(GetTask(31),2,10)
	SetTask(31,Uworld31)
	Msg2Player("Nhận nhiệm vụ: Giúp Đồng Tịch Nhan đến Khoái Hoạt lâm bắt 1 con Kim Tơ Hầu ")
	AddNote("Nhận nhiệm vụ: Giúp Đồng Tịch Nhan đến Khoái Hoạt lâm bắt 1 con Kim Tơ Hầu ")
end;

function enroll_get_no()
end;
