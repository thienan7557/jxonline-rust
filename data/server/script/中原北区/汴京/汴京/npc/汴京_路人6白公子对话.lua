--中原北区 汴京府 路人6白公子对话

function main(sel)
	x = GetTask(12)
	Uworld123 = GetTask(123)
	if (x > 0) and (x < 256) and (HaveItem(231+x) == 1) and (GetLevel() >= 20) and GetRepute and GetGameTime and AddRepute and (GetRepute() >= 20) then			-- 等级过20、声望过20、有任务、有信函能对应上，可以开始收买
		if (GetSex() == 0) then		-- 玩家是男角色
			Talk(2,"W12_sale_get","Vị thiếu hiệp này phong thái ung dung, là người bất phàm. Khắp vùng Hoàng Hà này ai cũng biết tiếng. Bổn thiếu gia vốn cũng ngưỡng mộ đã lâu. ","Ghét. Ngươi muốn gì thì cứ nói ra đi. Đừng có rào trước đón sau nữa ")
		else
			Talk(2,"W12_sale_get","Vị cô nương này xin đẹp như hoa, chim sa nhạn lạc. Khắp vùng Hoàng Hà này ai cũng biết tiếng. Bổn thiếu gia vốn cũng ngưỡng mộ đã lâu. ","Ghét. Ngươi muốn gì thì cứ nói ra đi. Đừng có rào trước đón sau nữa ")
		end
	elseif (Uworld123 == 20) and (HaveItem(379) == 1) then		-- 唐不染任务：有任务并且有信函
		Talk(3,"Uworld123_step1","Thư của bất Nhiễm công tử cuối cùng đã đến! Đã đợi lâu quá rồi, để ta xem xem huynh nói gì!","Thì ra là vậy! Thật hay quá! Quả là trời không phụ lòng người! Đợi đã, ta sẽ lập tức viết thư cho huynh ấy!","Xong rồi! Xin chuyển bức thư này cho Bất Nhiễm công tử.")
	elseif (Uworld123 == 30) and (HaveItem(380) == 0) then		-- 信丢了
		Talk(1,"","Ngươi làm việc như thế à? Thư chưa lấy mà đã vội vàng đi rồi?")
		AddEventItem(380)
		Msg2Player("Quay lại để nhận thư của Bạch Công tử ")
	else
		Talk(1,"","Trăm vạn thiết mã của chúng ta một khi đã Nam hạ thì bọn người Tống kia làm sao có thể chống đỡ được? Lúc đó thì cả giang sơn, gấm vóc và mỹ nữ của bọn chúng đều thuộc về bộ tộc Nữ Chân của ta! ha ha ha! ")
	end
end;

function W12_sale_get()
	Say("Nếu đã như vậy Tại hạ xin nói thẳng. Xin hỏi ngươi có thể cho ta xem bức mật hàm trong người của ngươi kia được không? ở đây tại hạ có 20000 lượng gọi là có chút lòng thành.",2,"Thứ lỗi. Ta phải nghe theo lời dặn của Dịch quan, không giao bức mật hàm này cho người khác /W12_sale_no","Vậy nếu như ta tặng ngươi 20000 lương bạc và tấm áo da này thì thế nào? /W12_sale_yes")
	--Say("Nếu đã như vậy Tại hạ xin nói thẳng. Xin hỏi ngươi có thể cho ta xem bức mật hàm trong người của ngươi kia được không? ở đây tại hạ có 20000 lượng gọi là có chút lòng thành.",1,"Thứ lỗi. Ta phải nghe theo lời dặn của Dịch quan, không giao bức mật hàm này cho người khác /W12_sale_no")
end

function W12_sale_yes()
	if (GetSex() == 0) then
		Talk(1,"","Huynh đài đúng là người rộng rãi! Sau này khi Đại Kim công phá được Lâm An nhất định sẽ mời huynh đến tệ xá để uống trà! ")
	else
		Talk(1,"","Cô nương thật là người rộng rãi!.Sau này khi Đại Kim công phá được Lâm An nhất định sẽ mời cô nương đến tệ xá để uống trà! ")
	end
	x = GetTask(12)
	DelItem(231 + x)		-- 删除道具
	SetTask(12,GetGameTime()+7200)			-- 在线时间2小时后可以重复送信任务
	Earn(20000)
	Msg2Player("Ngươi đem bức mật hàm của Dịch quan, bán cho người Kim. Danh tiếng của ngươi đã bị giảm xuống ")
	AddNote("Ngươi đem bức mật hàm của Dịch quan, bán cho người Kim. Danh tiếng của ngươi đã bị giảm xuống ")
	i = GetRepute()
	if (i >= 20) then			-- 扣声望20点，不够20就扣光（小于10的话前面已设定不让做）
		AddRepute(-1 * 20)
	else
		AddRepute(-1 * i)
	end
end

function W12_sale_no()
	Talk(1,"","Hà tất phải cố chấp như vậy?Những kẻ không hiểu được thời thế, liệu có ích gì? Tận trung báo quốc không bằng vinh hoa phú quý hưởng suốt đời! Cho dù là Nhạc Phi cũng đành nuốt hận ở Phong Ba Đình!")
end

function Uworld123_step1()
	AddEventItem(380)
	SetTask(123,30)
	DelItem(379)
	Msg2Player("Nhận được thư của Bạch công tử ")
end

function no()
end
