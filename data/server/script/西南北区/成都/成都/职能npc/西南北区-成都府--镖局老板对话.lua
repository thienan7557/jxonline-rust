--description: 西南北区成都府镖局老板 
--author: yuanlan	
--date: 2003/3/5
-- Update: Dan_Deng(2003-08-12)
-- T2-hub: cắt Include branch_zhonglitasknpc/newtask_head (hệ nhiệm vụ phụ tuyến chưa cài)
function main(sel)
	Say("Một kiếm dọc ngang trời đất! Chưa có ai đối thủ! Ngươi đến có việc gì?",2,"Ta đến làm nhiệm vụ cấp 40 của Nga My Phái/emei_fourtytask","Không có gì! Ngưỡng mộ nên đến xem thôi!/no")
end;

-- T2-hub: cắt hàm nhiệm vụ phụ tuyến của镖 cục (hệ nhiệm vụ phụ tuyến chưa cài)

function emei_fourtytask()
	UTask_em = GetTask(1);
	if (UTask_em == 40*256+40) then 							--峨嵋派40级任务
		Talk(6, "", "Nghe nói quý Tiêu Cục có một bức 'phù dung cẩm kê đồ'của Tống Huy Tông, ta muốn mua, xin hỏi bao nhiêu tiền?", "Khẩu khí lớn nhỉ! Ngươi biết giá cả của bức tranh đó không? Bao nhiêu tiền cũng không bán đâu!", "Các ngươi vận chuyển hàng hóa cần gì bức tranh đó? Thôi để cho ta đi, cần điều kiện gì cứ nói thẳng ra!", "Ngươi rất khảng khái! Được! Nếu có thể tìm ba món đồ thì ta sẽ dâng hai tay bức tranh 'Phù Dung Cẩm Kê đồ' cho.", "Ba món gì vậy?", "<color=Red>Linh Xạ Hương Nang<color>,<color=Red> Ưng Tình Hộ Thân phù<color> và <color=Red>Bích Tỷ Giới Chỉ<color>, toàn là những thứ mang sự may mắn bảo vệ việc làm ăn của tiêu cục, nhưng mà khó tìm lắm đó!")
		SetTask(1, 40*256+50)
		SetTask(29,0)				-- 开始子任务之前先清零
		AddNote("Đối thoại với ông chủ Tiêu Cục, tiếp nhận nhiệm vụ, vào thành tìm Linh Xạ Hương Nang, Ưng Tình Hộ Thân phù và Bích Tỷ Giới chỉ.")
		Msg2Player("Chủ tiêu cục yêu cầu bạn tìm Linh Xạ Hương Nang, Ưng Tình Hộ Thân phù và Bích Tỷ Giới Chỉ để đối lấy 'Phù Dung Cẩm Kê đồ'")
	elseif ((UTask_em == 40*256+60) and (HaveItem(21) == 0)) then		-- 道具丢失的处理
		AddEventItem(21)
		Talk(1,"","Ta mới vừa đem tranh ra, ngươi chạy đi đâu vậy? May mà ta giữ lời hứa!")
	elseif (UTask_em == 40*256+50) then	-- 峨嵋派40级任务中
		if (HaveItem(166)== 1  and  HaveItem(167)== 1  and  HaveItem(168)== 1) then
			Talk(1,"","Ngươi trong giang hồ chữ tín đi đầu, ban đầu ta chỉ muốn ngươi thấy khó để nản lòng, không ngờ ngươi đã tìm đủ ba món. Tốt! Ta giao 'Phù Dung Cẩm Kê đồ' cho ngươi đây!")
			DelItem(166)
			DelItem(167)
			DelItem(168) 
			AddEventItem(21)
			Msg2Player("Được 'Phù Dung Cẩm Kê đồ'.")
			SetTask(1, 40*256+60)
			SetTask(29,0)
			AddNote("giao Linh Xạ Hương Nang, Ưng Tình Hộ Thân phù và Bích Tỷ Giới Chỉ đổi lấy 'Phù Dung Cẩm Kê Đồ' của ông chủ tiêu cục.")
		else									--没有做完三个任务
			Talk(1,"","Tìm đủ <color=Red>Linh Xạ Hương Nang<color>, <color=Red>Ưng Tình Hộ Thân phù <color> và <color=Red>Bích Tỷ Giới Chỉ<color> đi mới tính tiếp.")
		end
	else
		Talk(1,"","Tiêu sư của tiêu cục chúng ta ai cũng võ nghệ cao cường, đơn đặt hàng nhận được nếu ai dám ngang nhiên đến cướp thì không biết lượng sức tý nào!")
	end
end

function no()
end
