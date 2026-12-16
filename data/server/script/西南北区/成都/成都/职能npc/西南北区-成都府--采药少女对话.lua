--西南北区 成都府 采药少女对话（“采集药材”任务）
-- Update: Xiao_Yang(2004-04-26)（增加“采集药材任务”）

Include("\\script\\global\\repute_head.lua")

function main(sel)
	Uworld132 = GetTask(132)
	Uworld133 = GetByte(GetTask(133),1)
	if (Uworld132 == 10) and (HaveItem(112) == 1) and (HaveItem(113) ==1) and (HaveItem(114) ==1) and (HaveItem(115) ==1) and (HaveItem(116) ==1) then
		Talk(2,"Uworld132_finish","Tiểu cô nương! Những thứ cô cần đều ở chỗ ta","Thật à! Cảm ơn ngươi nhiều lắm!")
	elseif (GetLevel() >= 20) and GetRepute and GetReputeLevel and (GetReputeLevel(GetRepute()) >= 2) and ((Uworld132 < 10) or (GetGameTime and (GetGameTime() > Uworld132) and (Uworld132 > 255))) then		-- “采集药材”任务允许启动
		if (Uworld133 >= 5) then
			SetTask(133,0)
		end
		Talk(5,"Uworld132_get","ầy...","Tiểu cô nương có việc gì lo lắng vậy?","Hiệu thuốc của ta gần đây thiếu vài vị thuốc chủ yếu. Toàn bộ số thuốc đó ở Thương Châu đều bị các ông chủ lớn mua hết rồi,danh dự của ông chủ đã bị mất sạch, nếu không có cách để chế những dược liệu này thì không biết phải làm sao nữa.","Chuyện buôn bán ta không hiểu nhưng cũng thường đến tiệm của muội mua thuốc, có khó khăn gì cứ nói ra biết đâu ta có thể giúp muội.","Thật sao? Người biết ở đâu có thể tìm được 5 loại: Tử Mục Túc, Địa Cẩm Thảo, Thiến Thảo, Hổ Nhĩ thảo, Linh Chi không?","Ha ha,! May quá! Những loại thuốc này ta đã từng thấy qua trong Dược Vương Cốc")
	else
		i = random(0,2)
		if (i == 0) then
			Talk(1,"","Vùng Thành Đô có rất nhiều núi,gần thì có núi Nga Mi,núi Thanh Thành, xa một chút thì có núi Tứ Cô Nương, núi Dân Sơn, núi nhiều thảo dược tự nhiên sẽ nhiều, đặc biệt là Xuyên Bối, Thiên Ma, Trùng Thảo")
		elseif (i == 1) then
			Talk(1,"","Thảo dược muội hái về, một ít tự mình dùng, một ít bán cho các tiệm thuốc, để lấy tiền nuôi sống mình và bà nội.")
		else
			Talk(1,"","Cha mẹ muội mất sớm, chỉ còn mình ta và bà nội sống nương tựa vào nhau, bà nội là người thân duy nhất của muội")
		end
	end
end;

function Uworld132_get()
	Say("Vậy người có thể giúp ta hái một ít mang về đây không?",2,"Chỉ là chuyện nhỏ, cô nương hãy đợi 1 lúc. /Uworld132_yes","ở đó quái vật rất nhiều, tại hạ tài kém lực thấp, tốt hơn là nên tập luyện võ công trước vậy. /Uworld132_no")
end

function Uworld132_yes()
	SetTask(132,10)
	Msg2Player("Ngươi nhớ là đã thấy được 5 vị dược liệu Tử Mục Túc, Địa Cẩm Thảo, Thiến Thảo, Hổ Nhĩ Thảo, Linh Chi ở Dược Vương Cốc, hứa sẽ tìm giúp cô gái hái thuốc. ")
end

function Uworld132_no()
end

function Uworld132_finish()
	
	local nResult = 0;
	
	-- 检查物品是还存在，如果非 1 则直接 return
	for i=112, 116 do
		nResult = HaveItem(i);
		if nResult~=1 then
			return
		end;
		DelItem(i);
	end;
	
	if GetGameTime then SetTask(132,GetGameTime()+3600) end
	
	Uworld133 = GetByte(GetTask(133),1)
	Uworld133_2 = GetByte(GetTask(133),2)
	Cur_date = tonumber(os.date("%d"))
	if (Uworld133_2 == Cur_date) then
		Uworld133 = Uworld133 + 1
	else
		Uworld133 = 1
	end
	if AddRepute then AddRepute(Uworld133) end
	Msg2Player("Bạn đạt được"..Uworld133.."điểm danh vọng")
	if (Uworld133 >= 5)then
		SetTask(133,0)
		if AddRepute then AddRepute(10) end
		Msg2Player("Vì đã nhiều lần ra tay giúp đỡ, bạn được thêm 10 điểm thưởng thanh thế nữa! ")
	else
		Uworld133 = SetByte(Uworld133,2,Cur_date)
		SetTask(133,Uworld133)
	end
end
