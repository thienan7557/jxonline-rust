--唐门帮助NPC

Include("\\script\\global\\map_helper.lua")
-- T2-hub: cắt Include dragonfive.lua (hệ nhiệm vụ giáo dục tân thủ chưa cài)
npc_name = "Quản Gia"

function main(sel)

UTask_tm = GetTask(2)

if (UTask_tm < 10*256) then						--未接唐门入门任务，未入唐门
	if (GetFaction() ~= "") then				--如果玩家已经属于另一门派
		Say("Ta đã ở Đường môn mười mấy năm nay, không chuyện gì không biết! Ngươi muốn hỏi gì?", 3, "Tìm hiểu quý phái/org", "Tìm hiểu các vị cao thủ Đường Môn/member", "Tìm hiểu bố cục nơi này/config")
		return
	else
		Say("Ta đã ở Đường môn mười mấy năm nay, không chuyện gì không biết! Ngươi muốn hỏi gì?", 4, "Tìm hiểu quý phái/org", "Tìm hiểu các vị cao thủ Đường Môn/member", "Tìm hiểu bố cục nơi này/config", "Làm sao để nhập môn?/task1")
		return	
	end
end;
	
if (UTask_tm == 70*256) then					--唐门已经出师		
	Say("Thì ra là đồng môn trước đây, có chuyện gì thế?", 5, "Tìm hiểu lại Đường Môn/org", "Tìm hiểu lại đồng môn trước kia/member", "Tìm hiểu lại bố cục nơi này/config", "Còn nhiệm vụ nào để làm nữa/task3","Tìm hiểu sở trường luyện công/map_help") -- T2-hub-fix: cắt option skill_help (map_helper chưa có hàm này)
	return
end;	

Say("Ta đã ở Đường môn mười mấy năm nay, không chuyện gì không biết! Ngươi muốn hỏi gì?", 5, "Tìm hiểu bổn môn/org", "Tìm hiểu đồng môn/member", "Tìm hiểu bố cục nơi này/config", "Tìm hiểu nhiệm vụ /task3","Tìm hiểu sở trường luyện công/map_help") -- T2-hub-fix: cắt option skill_help (map_helper chưa có hàm này)

end;

----------------------------------------------------------------------------------------------

function org()
Say("Muốn tìm hiểu phương diện nào?", 4, "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;


function member()
Say("Muốn tìm hiểu ai?", 10, "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;


function config()
Say("Muốn tìm hiểu phương diện nào?", 3, "Các vùng lân cận/c1",  "Đường Gia Bảo/c2", "Xung quanh Đường Gia Bảo/c3")
end;


function task1()
Say("Bổn môn chỉ thu nhận Đệ tử hệ Mộc, không phân nam nữ. Muốn nhập môn học nghệ, cần thông qua nhiệm vụ nhập môn.", 1, "Tìm hiểu cụ thể nhiệm vụ nhập môn/v1")
end;


function task2()
Say(" Ngươi đã xuất sư, không cần làm nhiệm vụ bổn môn nữa,  ký hiệu nhiệm vụ là "..UTask_tm..".", 0)
end;


function task3()

UTask_tm = GetTask(2)

if (UTask_tm < 10*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ nhập môn/v1")
end;

if (UTask_tm == 10*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", giờ đã nhập môn, tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Ma Vũ Châm/v2")
end;

if (UTask_tm > 10*256) and (UTask_tm < 20*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Ma Vũ Châm/v2")
end;

if (UTask_tm == 20*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Đường U/v3")
end;

if (UTask_tm > 20*256) and (UTask_tm < 30*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Đường U/v3")
end;

if (UTask_tm == 30*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Hỏa Khí Phổ /v4")
end;

if (UTask_tm > 30*256) and (UTask_tm < 40*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Hỏa Khí Phổ /v4")
end;

if (UTask_tm == 40*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ Cảnh Tử Kỳ /v5")
end;

if (UTask_tm > 40*256) and (UTask_tm < 50*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ Cảnh Tử Kỳ /v5")
end;

if (UTask_tm == 50*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ ám Khí Phổ /v6")
end;

if (UTask_tm > 50*256) and (UTask_tm < 60*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ ám Khí Phổ /v6")
end;

if (UTask_tm == 60*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", tiếp theo có thể tiến hành:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_tm > 60*256) and (UTask_tm < 70*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Nhiệm vụ xuất sư /v7")
end;

if (UTask_tm >= 70*256) and (UTask_tm < 80*256) then	
Say(" Muốn nhập môn học nghệ, phải hoàn thành nhiệm vụ nhập môn. Sau khi nhập môn, lần lượt hoàn thành 5 nhiệm vụ của môn phái, sẽ học được võ công, được phong danh hiệu. Hoàn thành nhiệm vụ xuất sư thì có thể xuất sư. Hiện đã"..UTask_tm..", nhiệm vụ đang tiến hành là:", 1, "Trùng phản sư môn/v8")
end;

end;

----------------------------------------------------------------------------------------------

function o1()
Say("Trong con mắt của người ngoài, bổn môn là 1 gia tộc thần bí, ám khí và hoả khí uy chấn thiên hạ, danh chấn giang hồ đã hơn trăm năm nay", 4, "Biết rồi/ok", "Vị trí địa lý /o2", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o2()
Say("Bổn môn ở Nam Trúc Hải, bên ngoài tuy u nhàn thanh tịnh, nhưng bên trong cạm bẫy trùng trùng. Không có người hướng dẫn, người ngoài khó mà vào được!", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Địa vị giang hồ /o3", "Đặc sắc môn phái/o4")
end;

function o3()
Say("Bổn môn và Thúy Yên Môn được xem là 'Võ Lâm Nhị môn'. ám khí, hỏa khí, y dược, cạm bẫy đều đạt đến tối cao. Giang hồ chỉ cần nhắc đến tên bổn môn là mặt đã biến sắc", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Đặc sắc môn phái/o4")
end;

function o4()
Say("đệ tử bổn môn hành sự bí hiểm. Không màng thị phi. Kẻ tồn tại mới là anh hùng!", 4, "Biết rồi/ok", "Khởi nguyên môn phái/o1", "Vị trí địa lý /o2", "Địa vị giang hồ /o3")
end;

--------------------------------

function m1()
Say("Vị trí: <color=blue>phòng khách<color>  Tọa độ: <color=blue>202,199<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> Kiêu căng ngạo mạn nhưng rất quyết đoán!", 10, "Biết rồi/ok", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m2()
Say("Vị trí: <color=blue>phòng ám khí<color>  Tọa độ: <color=blue>199,200<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> Tài nghệ chế tạo ra ám khí thiên hạ vô địch. Tính cách thâm trầm, vui buồn không thể hiện ra ngoài", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m3()
Say("Vị trí: <color=blue>phòng Hỏa khí<color>  Tọa độ: <color=blue>200,200<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> Bậc thầy về chế tạo hỏa khí, khiến người trong võ lâm nhắc đến tên đã biến sắc. Tính tình nóng nhu lửa, nhưng rất trung thành, sau khi đứa con chết đi tâm tánh thay đổi ", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m4()
Say("Vị trí: <color=blue>phòng Y dược<color>  Tọa độ: <color=blue>200,200<color>  phụ trách: <color=blue>nhiệm vụ<color><enter>tinh thông y thuật và độc dược, tánh tình quái lạ, cố chấp", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m5()
Say("Vị trí: <color=blue>phòng Võ công<color>  Tọa độ: <color=blue>200,200<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> Tính tình nhu nhã và ôn hoà,tuy là 1 trong 4 người vị trí cao trong Đường Môn, nhưng luôn điềm đạm khiên tốn.", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m6()
Say("Vị trí: <color=blue>phòng Nghị sự<color>  Tọa độ: <color=blue>199,200<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> con trưởng của Đường Cừu, thông minh lanh lợi, văn võ song toàn.", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m7()
Say("Vị trí: <color=blue>Tế tổ đường<color>  Tọa độ: <color=blue>199,199<color>  phụ trách: <color=blue>nhiệm vụ<color><enter> con thứ của Đường Cừu, tính tình hào phóng, bác ái hiền lương", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Khuyết/m8", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m8()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>508,323<color>  phụ trách: <color=blue>Giao dịch binh khí<color>", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khinh/m9", "Đường Độc/m10")
end;

function m9()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>506,322<color>  phụ trách: <color=blue>Giao dịch trang bị<color>", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Độc/m10")
end;

function m10()
Say("Vị trí: <color=blue>Quãng trường<color>  Tọa độ: <color=blue>504,322<color>  phụ trách: <color=blue>Giao dịch dược phẩm<color>", 10, "Biết rồi/ok", "Chưởng môn Đường Cừu/m1", "Truy Hồn Tẩu Đường Nhàn/m2", "Tiêu Nhiêm Tẩu Đường Vân/m3", "Tuyệt Xuân Tẩu Đường Dã /m4", "Bạch Bào Tẩu Đường Hạc/m5", "Đường Nhất Trần/m6", "Đường Bất Nhiễm/m7", "Đường Khuyết/m8", "Đường Khinh/m9")
end;

--------------------------------

function c1()
Say("Phía nam tiếp với Thành Đô.", 3, "Biết rồi/ok", "Đường Gia Bảo/c2", "Xung quanh Đường Gia Bảo/c3")
end;

function c2()
Say("Trung tâm gồm: phòng khách (508,322) , Phòng Chính (511,319) , Tế tổ đường (514,318) .<enter> phía Đông có: phòng Hỏa khí (512,324) , phòng Y dược (515,322) .<enter>phía Tây có Phòng Nghị sự (507,319) , phòng ám khí (504,317) , phòng Võ công (509,317) ", 3, "Biết rồi/ok", "Các vùng lân cận/c1", "Xung quanh Đường Gia Bảo/c3")
end;

function c3()
Say("Phía nam thông qua Trúc Hải Tam Quan.<enter> phía Đông đến Trúc Tơ động (522,326) .<enter>phía Tây đến Phỉ Thúy hồ (495,314) .<enter>phía Bắc đến Vô Tâm cốc (527,292) .", 3, "Biết rồi/ok", "Các vùng lân cận/c1", "Đường Gia Bảo/c2")
end;

--------------------------------

function v1()							
Talk(6, "", "Thông qua hoàn thành nhiệm vụ này, ngươi có thể gia nhập Đường Môn, trở thành <color=blue>Tạp Dịch<color>, học được võ công <color=blue>Tích Lịch đơn<color>.<enter>Tiếp nhận nhiệm vụ, cần phải đạt điều kiện sau: Ngũ hành thuộc tính: hệ Mộc, đẳng cấp đạt đến 10, không làm nhiệm vụ nhập môn của bất kỳ môn phái nào","Bước 1: Đến <color=blue>lối vào Trúc Hải Tam Quan<color> gặp 1 <color=blue>Đường Môn Tráng Đinh (453,358)<color>, tiếp nhận nhiệm vụ, qua Trúc Hải Tam Quan.", "Bước 2: Đến cửa thứ nhất đánh bại <color=blue>Đại Mã hầu<color>, lấy được <color=red>gậy trúc màu xanh<color>.", "Bước 3: Đến cửa thứ hai trả lời câu hỏi của <color=blue>Đường Môn Tráng Đinh (468,350)<color> về Cửu Cung đồ, lấy được <color=red>gậy trúc màu trắng<color>. Cần phải đánh bại <color=blue>Đại Mã hầu, Đại Dã hầu<color>mới lấy được đáp án!", "Bước 4: Đến cửa thứ ba trả lời câu hỏi của<color=blue>Đường Môn Tráng Đinh (473,343)<color> về Bát quái, lấy được <color=red>gậy trúc màu tím<color>.Cần phải đánh bại <color=blue>Đại Mã hầu, Đại Dã hầu, Đại Hắc Diệp Hầu<color> mới lấy được đáp án!", "Bước 5: Đến <color=blue>lối ra Trúc Hải Tam Quan<color>, giao 3 cây gậy trúc cho <color=blue>Đường Môn Tráng Đinh (479,339)<color>, hoàn thành nhiệm vụ.")
end;


function v2()
Talk(7, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Tráng Đinh <color>, học được võ công <color=blue>Đường Môn ám khí, Đường Môn Đao pháp<color>.<enter>Tiếp nhận nhiệm vụ này cần phải là đệ tử trên cấp 10","Bước 1: Đến <color=blue>phòng Võ công<color> gặp <color=blue>Đường Hạc <color>, tiếp nhận nhiệm vụ, đi <color=blue>Thành Đô <color> tìm <color=red>Ma Vũ châm<color>.", "Bước 2: Đến <color=blue>Thành Đô <color>, gặp <color=blue>Mai Nương (389,315)<color> biết được cần phải đi tìm <color=blue>Tôn Uyển<color>.", "Bước 3: Đến phía đông nam Thành Đô Đông Nam tìm <color=blue>Tôn Uyển (394,323)<color>, tiếp nhận nhiệm vụ, dùng <color=red>Nhẫn Mã Não<color> đổi Ma Vũ châm.", "Bước 4: đến <color=blue>tiệm Tạp hóa<color> mua <color=red>Nhẫn Mã Não<color>.", "Bước 5: Trở lại gặp Tôn Uyển, giao Nhẫn Mã Não, lấy được <color=red>Ma Vũ châm<color>.", "Bước 6: Trở về <color=blue>phòng Võ công<color>, giao <color=red>Ma Vũ châm<color> cho <color=blue>Đường Hạc <color>, hoàn thành nhiệm vụ.")
end;


function v3()
Talk(8, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Hộ Viện<color>, học được võ công <color=blue>Đoạt Hồn Tiêu, Tâm Nhãn <color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 20 và đã hoàn thành nhiệm vụ Ma Vũ châm","Bước 1: Đến <color=blue>phòng Nghị sự<color> gặp <color=blue>Đường Nhất Trần<color>, tiếp nhận nhiệm vụ, đến <color=blue>Vô Tâm cốc<color> khuyên nhủ <color=blue>Đường U<color>.", "Bước 2: Đến <color=blue>phía bắc Vô Tâm cốc<color>, nhấp vào <color=blue>cửa gỗ (528,291)<color>, tiếp nhận nhiệm vụ, đến Vô Tâm cốc tìm <color=blue>4 chữ khẩu quyết<color>.", "Bước 3: Đến Vô Tâm cốc đánh bại 4 con <color=blue>Xá Lị tinh<color> và <color=blue>Hoán hùng tinh<color>, lấy được <color=red>4 chiếc khăn tơ<color>trên đó có 4 câu khẩu quyết", "Bước 4: Quay lại đối thoại với Đường U, tiếp nhận nhiệm vụ, đến phía tây <color=blue>Phỉ Thúy hồ<color> tìm <color=red>Kim Hạng khuyên<color>.", "Bước 5: Đến <color=blue>Phỉ Thúy hồ<color>, đánh bại <color=blue>Xích Diệm Ngạc<color>, lấy được <color=red>Kim Hạng khuyên<color>", "Bước 6: Trở lại <color=blue>Vô Tâm cốc<color>, Đường U sẽ bảo ngươi mang <color=red>Kim Hạng khuyên<color> cho <color=blue>Chưởng môn Đường Cừu<color>.", "Bước 7: Quay về <color=blue>phòng khách<color>, giao <color=red>Kim Hạng khuyên<color> cho <color=blue>Đường Cừu <color>, hoàn thành nhiệm vụ. Nếu Kim Hạng khuyên bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;


function v4()
Talk(6, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Giới Tiền Hộ vệ<color>, học được võ công <color=blue>Truy Tâm Tiễn<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 30 và đã hoàn thành nhiệm vụ Đường U","Bước 1: Đến <color=blue>Tế tổ đường<color> gặp <color=blue>Đường Bất Nhiễm<color>, tiếp nhận nhiệm vụ, đi lấy<color=red>Hỏa Khí phổ<color>.", "Bước 2: Đến <color=blue>Bạch Vân động<color>, đánh bại thổ phỉ <color=blue>Đại đầu mục Cuồng Sa<color>, tiếp nhận nhiệm vụ, vào trong động tìm <color=red>Chìa khóa bảo rương<color>.", "Bước 3: Vào động đánh bại 4 tên <color=blue>tiểu đầu mục Độc Nhĩ, Thiết Tý, Quỷ ảnh, Lệ Quyền<color> sẽ lấy được <color=red>Chìa khóa<color>.", "Bước 4: Mở <color=blue>Bảo rương (230,199)<color>, lấy được <color=red>Hỏa Khí phổ<color>.", "Bước 5: Trở về <color=blue>phòng Hỏa khí<color>, giao <color=red>Hỏa Khí phổ<color> cho <color=blue>Đường Vân <color>, hoàn thành nhiệm vụ.")
end;


function v5()
Talk(7, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Nhập Các đệ tử<color>, học được võ công <color=blue>Mạn Thiên Hoa Vũ, Thối Độc Thuật<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 40 và đã hoàn thành nhiệm vụ Hỏa Khí phổ ","Bước 1: Đến <color=blue>phòng Y dược<color> gặp <color=blue>Đường Dã<color>, tiếp nhận nhiệm vụ, hóa giải ân oán giữa Đường Dã và Cảnh Tử Kỳ ", "Bước 2: Đến phía tây <color=blue>Thanh Thành sơn<color> tìm <color=blue>Cảnh Tử Kỳ (230,245)<color>. Trước tiên đánh bại 5 con dã thú: <color=blue>Sói xám<color>, <color=blue>Mãnh hổ<color>, <color=blue>Kim Tiền báo<color>, <color=blue>Heo rừng<color> và <color=blue>Gấu nâu<color>, sau đó tiếp nhận nhiệm vụ, giúp con gái Cảnh Tử Kỳ trị bệnh", "Bước 3: Trở lại <color=blue>phòng Y dược<color>, hỏi <color=blue>Đường Dã<color> về <color=blue>bài thuốc<color>.", "Bước 4: Đến đông bắc <color=blue>Thanh Thành sơn<color>, lên <color=blue>Thanh Dương phong<color>, đánh bại <color=blue>Hắc Ưng, Hung Thứu, Linh Điêu<color>, lấy được 5 Dược liệu: <color=red>Da cóc, gan rắn độc, hạt Anh túc, đuôi rết độc, đầu Thiên tàm<color>.", "Bước 5: Giao dược liệu Cảnh Tử Kỳ, hóa giải được ân oán", "Bước 6: Trở về phòng Y dược gặp Đường Dã, hoàn thành nhiệm vụ.")
end;


function v6()
Talk(7, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Tứ Lão môn nhân<color>, học được võ công <color=blue>Thiên La Địa Võng<color>.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 50 và đã hoàn thành nhiệm vụ Cảnh Tử Kỳ ","Bước 1: Đến <color=blue>phòng ám khí<color> gặp <color=blue>Đường Nhàn<color>, tiếp nhận nhiệm vụ, đi tìm <color=red>'ám khí phổ'<color>.", "Bước 2: Đến <color=blue>phòng Nghị sự<color>,gặp <color=blue>Đường Nhất Trần<color>, biết được <color=blue>Tam sư huynh Đường Hòa<color> và <color=blue>Ngũ sư huynh Đường Nguyên <color> đã đi ngang phòng ám khí, hành động của 2 người rất khả nghi", "Bước 3: Đến <color=blue>Giang Tân thôn <color> tìm <color=blue>Đường Nguyên <color>, biết được <color=blue>Đường Hòa<color> đang ở <color=blue>Hưởng Thủy động<color>.", "Bước 4: Đến <color=blue>Hưởng Thủy động<color>, đánh bại <color=blue>Đường Hòa<color>, biết được <color=red>'ám khí phổ'<color> đang được giấu trong động", "Bước 5: Tiếp tục đánh bại <color=blue>Thiết Chùy Ma Vương<color> hoặc <color=blue>Thiết Quyền Diêm La<color>, sẽ lấy được <color=red>'ám khí phổ'<color>.", "Bước 6: Trở về <color=blue>phòng ám khí<color>, giao <color=red>'ám khí phổ'<color> cho <color=blue>Đường Nhàn<color>, hoàn thành nhiệm vụ. Nếu ám khí phổ bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;


function v7()
Talk(6, "", "Thông qua hoàn thành nhiệm vụ này, ngươi được phong là <color=blue>Thiên Thủ Thần Vệ<color>, thuận lợi xuất sư.<enter>Tiếp nhận nhiệm vụ cần phải là đệ tử cấp 50 và đã hoàn thành nhiệm vụ ám khí phổ ","Bước 1: Đến <color=blue>phòng khách<color> gặp <color=blue>Chưởng môn Đường Cừu<color>, tiếp nhận nhiệm vụ, đến <color=blue>Trúc Tơ động<color> đoạt lại <color=red>Thất Tinh Tuyệt Mệnh kiếm<color>.", "Bước 2: Đến <color=blue>tầng 1 Trúc Tơ động<color> đánh bại <color=blue>Mãng Hán đầu lĩnh<color>, sẽ lấy được <color=red>Chìa khóa lên tầng 2<color>.", "Bước 3: Đến <color=blue>tầng 2 Trúc Tơ động<color> đánh bại <color=blue>Mãng Hán đầu lĩnh<color> hoặc <color=blue>Điểm Tình hổ<color>, sẽ lấy được <color=red>Chìa khóa lên tầng 3<color>.", "Bước 4: Đến <color=blue>tầng 3 Trúc Tơ động<color>, có 2 chiếc <color=blue>Bảo rương <color>, trong đó có 1 chiếc chứa <color=red>Thất Tinh Tuyệt Mệnh kiếm<color>.", "Bước 5: Trở lại <color=blue>phòng khách<color>, giao <color=red>Thất Tinh Tuyệt Mệnh kiếm<color> cho <color=blue>Chưởng môn Đường Cừu<color>, hoàn thành nhiệm vụ. Nếu Thất Tinh Tuyệt mệnh kiếm bị mất, phải thực hiện nhiệm vụ lại từ đầu.")
end;

function v8()
Talk(3,"","Sau khi trùng phản sư môn, ngươi được phong là <color=blue>Lục Các Trưởng Lão<color>, học được tuyệt học trấn phái <color=blue>Tiểu Lý Phi Đao, Thiên La Địa Võng, Tán Hoa Tiêu<color>.","Bước 1: Sau khi đẳng cấp đạt hơn 60,  đến <color=blue> Phòng khách <color> gặp <color=blue>Chưởng môn Đường Cừu<color>, xin được trùng phản Đường Môn.","Bước 2: Thông qua giao nộp <color=red>50000 lượng<color>, trùng phản Đường Môn.")
end;

--------------------------------

function ok()
end;
